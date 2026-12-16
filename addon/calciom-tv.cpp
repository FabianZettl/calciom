// CalcioM TV graphics: a ReShade add-on that shows the pictures CalcioM writes over the game (Direct3D 11 only).
// CalcioM draws every picture (src/tv.rs); this only slides it in, holds it and slides it out.
// It also takes a picture of the game when CalcioM asks for one (shot.req), before its own picture is drawn.
// Build: addon/bauen.sh. ReShade's headers are BSD-3-Clause OR MIT (c) Patrick Mours.
#include <reshade.hpp>
#include <d3d11.h>
#include <d3dcompiler.h>
#include <cstdint>
#include <cstring>
#include <vector>

// The file: this header, then w*h RGBA pixels with premultiplied alpha, top row first. Same layout in src/tv.rs.
// CTV2 adds frames (stacked top to bottom, h each) and the milliseconds of each frame; the last frame then holds.
struct Head { char magic[4]; uint32_t seq, w, h, ms, place; };
static_assert(sizeof(Head) == 24);
struct Anim { uint32_t frames, frame_ms; };

// A picture of the game: this header, then w*h RGBA pixels (alpha as the game left it), top row first. Read in src/ingamebilder.rs.
struct Shot { char magic[4]; uint32_t nr, w, h; };
static_assert(sizeof(Shot) == 16);

static HMODULE g_mod;
static wchar_t g_path[MAX_PATH], g_dir[MAX_PATH], g_req[MAX_PATH];
static FILETIME g_req_seen;
static ULONGLONG g_req_poll;
static bool g_req_first = true, g_shot_told = false;
static FILETIME g_seen;
static ULONGLONG g_poll, g_start;
static Head g_head;
static Anim g_anim;
static bool g_first = true, g_on = false, g_broken = false, g_told = false;
static ID3D11Device *g_dev;
static ID3D11DeviceContext *g_def;
static ID3D11VertexShader *g_vs;
static ID3D11PixelShader *g_ps;
static ID3D11BlendState *g_blend;
static ID3D11RasterizerState *g_rast;
static ID3D11DepthStencilState *g_depth;
static ID3D11SamplerState *g_samp;
static ID3D11Buffer *g_cb;
static ID3D11ShaderResourceView *g_tex;

template <class T> static void drop(T *&p) { if (p) { p->Release(); p = nullptr; } }
static void drop_all() { drop(g_tex); drop(g_cb); drop(g_samp); drop(g_depth); drop(g_rast); drop(g_blend); drop(g_ps); drop(g_vs); drop(g_def); drop(g_dev); g_on = false; }
static void say(const char *s) { reshade::log::message(reshade::log::level::info, s); }

static const char HLSL[] =
"cbuffer C : register(b0) { float4 r; float a; float f; float n; };\n"
"struct V { float4 p : SV_Position; float2 t : TEXCOORD0; };\n"
"V vs(uint i : SV_VertexID) { V o; o.t = float2(i & 1, i >> 1); o.p = float4(r.x + o.t.x * r.z, r.y - o.t.y * r.w, 0, 1); o.t.y = (f + o.t.y) / n; return o; }\n"
"Texture2D x : register(t0); SamplerState s : register(s0);\n"
"float4 ps(V v) : SV_Target { return x.Sample(s, v.t) * a; }\n";

static bool init(IDXGISwapChain *sc)
{
	if (g_dev) return true;
	if (FAILED(sc->GetDevice(__uuidof(ID3D11Device), (void **)&g_dev))) return false;
	ID3DBlob *v = nullptr, *p = nullptr;
	D3D11_BLEND_DESC b = {}; auto &t = b.RenderTarget[0];
	t = { TRUE, D3D11_BLEND_ONE, D3D11_BLEND_INV_SRC_ALPHA, D3D11_BLEND_OP_ADD, D3D11_BLEND_ONE, D3D11_BLEND_INV_SRC_ALPHA, D3D11_BLEND_OP_ADD, 15 };
	D3D11_RASTERIZER_DESC ra = {}; ra.FillMode = D3D11_FILL_SOLID; ra.CullMode = D3D11_CULL_NONE; ra.DepthClipEnable = TRUE;
	D3D11_DEPTH_STENCIL_DESC d = {}; d.DepthFunc = D3D11_COMPARISON_ALWAYS;
	D3D11_SAMPLER_DESC s = {}; s.Filter = D3D11_FILTER_MIN_MAG_MIP_LINEAR; s.AddressU = s.AddressV = s.AddressW = D3D11_TEXTURE_ADDRESS_CLAMP;
	D3D11_BUFFER_DESC c = { 32, D3D11_USAGE_DEFAULT, D3D11_BIND_CONSTANT_BUFFER };
	bool ok = SUCCEEDED(D3DCompile(HLSL, sizeof(HLSL) - 1, nullptr, nullptr, nullptr, "vs", "vs_4_0", 0, 0, &v, nullptr))
		&& SUCCEEDED(D3DCompile(HLSL, sizeof(HLSL) - 1, nullptr, nullptr, nullptr, "ps", "ps_4_0", 0, 0, &p, nullptr))
		&& SUCCEEDED(g_dev->CreateVertexShader(v->GetBufferPointer(), v->GetBufferSize(), nullptr, &g_vs))
		&& SUCCEEDED(g_dev->CreatePixelShader(p->GetBufferPointer(), p->GetBufferSize(), nullptr, &g_ps))
		&& SUCCEEDED(g_dev->CreateBlendState(&b, &g_blend)) && SUCCEEDED(g_dev->CreateRasterizerState(&ra, &g_rast))
		&& SUCCEEDED(g_dev->CreateDepthStencilState(&d, &g_depth)) && SUCCEEDED(g_dev->CreateSamplerState(&s, &g_samp))
		&& SUCCEEDED(g_dev->CreateBuffer(&c, nullptr, &g_cb)) && SUCCEEDED(g_dev->CreateDeferredContext(0, &g_def));
	drop(v); drop(p);
	if (!ok) drop_all();
	return ok;
}

// A new picture on disk: checked, then uploaded. The file there when the game starts is old and stays unseen.
static void poll()
{
	ULONGLONG now = GetTickCount64();
	if (now - g_poll < 250) return;
	g_poll = now;
	WIN32_FILE_ATTRIBUTE_DATA a;
	bool there = GetFileAttributesExW(g_path, GetFileExInfoStandard, &a);
	if (g_first) { g_first = false; if (there) g_seen = a.ftLastWriteTime; return; }
	if (!there || CompareFileTime(&a.ftLastWriteTime, &g_seen) == 0) return;
	HANDLE f = CreateFileW(g_path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, 0, nullptr);
	if (f == INVALID_HANDLE_VALUE) return;
	Head h = {}; Anim an = { 1, 0 }; DWORD n = 0;
	bool ok = ReadFile(f, &h, sizeof h, &n, nullptr) && n == sizeof h;
	bool v2 = ok && memcmp(h.magic, "CTV2", 4) == 0;
	if (v2) ok = ReadFile(f, &an, sizeof an, &n, nullptr) && n == sizeof an;
	ok = ok && (v2 || memcmp(h.magic, "CTV1", 4) == 0) && h.w >= 1 && h.w <= 2048 && h.h >= 1 && h.h <= 2048 && h.ms <= 60000 && h.place <= 2
		&& an.frames >= 1 && an.frames <= 64 && h.h * an.frames <= 8192 && an.frame_ms <= 10000;
	std::vector<uint8_t> px;
	if (ok) { px.resize(size_t(h.w) * h.h * an.frames * 4); ok = ReadFile(f, px.data(), DWORD(px.size()), &n, nullptr) && n == px.size(); }
	CloseHandle(f);
	g_seen = a.ftLastWriteTime;
	if (!ok) return;
	D3D11_TEXTURE2D_DESC d = { h.w, h.h * an.frames, 1, 1, DXGI_FORMAT_R8G8B8A8_UNORM, { 1, 0 }, D3D11_USAGE_IMMUTABLE, D3D11_BIND_SHADER_RESOURCE };
	D3D11_SUBRESOURCE_DATA s = { px.data(), h.w * 4 };
	ID3D11Texture2D *t = nullptr;
	drop(g_tex); g_on = false;
	if (FAILED(g_dev->CreateTexture2D(&d, &s, &t))) return;
	g_on = SUCCEEDED(g_dev->CreateShaderResourceView(t, nullptr, &g_tex));
	t->Release();
	g_head = h; g_anim = an; g_start = now;
	if (!g_told) { g_told = true; say("CalcioM TV: first picture shown"); }
}

// CalcioM's request: shot.req holds a number; the answer is shot-<number>.bin. A request there when the game starts is old.
static uint32_t shot_wanted()
{
	ULONGLONG now = GetTickCount64();
	if (now - g_req_poll < 100) return 0;
	g_req_poll = now;
	WIN32_FILE_ATTRIBUTE_DATA a;
	bool there = GetFileAttributesExW(g_req, GetFileExInfoStandard, &a);
	if (g_req_first) { g_req_first = false; if (there) g_req_seen = a.ftLastWriteTime; return 0; }
	if (!there || CompareFileTime(&a.ftLastWriteTime, &g_req_seen) == 0) return 0;
	HANDLE f = CreateFileW(g_req, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, 0, nullptr);
	if (f == INVALID_HANDLE_VALUE) return 0;
	char b[16] = {}; DWORD n = 0;
	bool ok = ReadFile(f, b, sizeof b - 1, &n, nullptr);
	CloseHandle(f);
	g_req_seen = a.ftLastWriteTime;
	uint32_t nr = 0;
	for (DWORD i = 0; ok && i < n && b[i] >= '0' && b[i] <= '9'; i++) nr = nr * 10 + uint32_t(b[i] - '0');
	return nr;
}

struct Job { std::vector<uint8_t> data; wchar_t path[MAX_PATH], tmp[MAX_PATH]; };
// written beside the game's thread (a full HD picture is 8 MB), whole and renamed so CalcioM never reads half of one
static DWORD WINAPI write_shot(LPVOID p)
{
	Job *j = static_cast<Job *>(p);
	HANDLE f = CreateFileW(j->tmp, GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
	if (f != INVALID_HANDLE_VALUE) {
		DWORD n = 0;
		bool ok = WriteFile(f, j->data.data(), DWORD(j->data.size()), &n, nullptr) && n == j->data.size();
		CloseHandle(f);
		if (!ok || !MoveFileExW(j->tmp, j->path, MOVEFILE_REPLACE_EXISTING)) DeleteFileW(j->tmp);
	}
	delete j;
	return 0;
}

static void shoot(reshade::api::effect_runtime *rt, uint32_t nr)
{
	uint32_t w = 0, h = 0;
	rt->get_screenshot_width_and_height(&w, &h);
	if (w == 0 || h == 0 || w > 8192 || h > 8192) return;
	Job *j = new Job;
	j->data.resize(sizeof(Shot) + size_t(w) * h * 4);
	Shot s = { { 'C', 'S', 'H', '1' }, nr, w, h };
	memcpy(j->data.data(), &s, sizeof s);
	// shortcut: ReShade hands 8- and 10-bit back buffers over as RGBA8; an HDR (16-bit float) buffer fails and no picture comes, convert when someone plays in HDR
	if (!rt->capture_screenshot(j->data.data() + sizeof s)) {
		delete j;
		if (!g_shot_told) { g_shot_told = true; say("CalcioM TV: this back buffer format can't be captured, no in-game pictures"); }
		return;
	}
	wchar_t num[16]; _ultow(nr, num, 10);
	if (wcslen(g_dir) + wcslen(num) + 16 > MAX_PATH) { delete j; return; }
	wcscpy(j->path, g_dir); wcscat(j->path, L"shot-"); wcscat(j->path, num); wcscat(j->path, L".bin");
	wcscpy(j->tmp, j->path); wcscat(j->tmp, L".tmp");
	HANDLE t = CreateThread(nullptr, 0, write_shot, j, 0, nullptr);
	if (t) CloseHandle(t); else delete j;
}

static void draw(IDXGISwapChain *sc)
{
	ULONGLONG age = GetTickCount64() - g_start;
	if (age >= g_head.ms) { g_on = false; drop(g_tex); return; }
	ID3D11Texture2D *bb = nullptr; ID3D11RenderTargetView *rtv = nullptr;
	if (FAILED(sc->GetBuffer(0, __uuidof(ID3D11Texture2D), (void **)&bb))) return;
	D3D11_TEXTURE2D_DESC bd; bb->GetDesc(&bd);
	// shortcut: 8-bit back buffer without sRGB conversion; HDR or sRGB output shows wrong brightness, convert when someone has it
	if (SUCCEEDED(g_dev->CreateRenderTargetView(bb, nullptr, &rtv))) {
		float W = float(bd.Width), H = float(bd.Height), k = H / 1080.0f;
		float w = g_head.w * k, h = g_head.h * k, m = 40.0f * k;
		if (w > W - 2 * m) { float q = (W - 2 * m) / w; w *= q; h *= q; }
		float left = float(age), right = float(g_head.ms - age);
		float e = (left < right ? left : right) / 400.0f; if (e > 1) e = 1;
		float in = 1 - (1 - e) * (1 - e);
		// 0 bottom centre, 1 left middle, 2 bottom right
		float x = g_head.place == 0 ? (W - w) / 2 : g_head.place == 1 ? m : W - w - m;
		float y = g_head.place == 1 ? (H - h) / 2 : H - h - m * 2;
		if (g_head.place == 0) y += (1 - in) * m * 2; else x += (g_head.place == 1 ? -1 : 1) * (1 - in) * m * 2;
				uint32_t fr = g_anim.frame_ms ? uint32_t(age / g_anim.frame_ms) : 0;
		if (fr >= g_anim.frames) fr = g_anim.frames - 1;
		float c[8] = { x / W * 2 - 1, 1 - y / H * 2, w / W * 2, h / H * 2, in, float(fr), float(g_anim.frames) };
		D3D11_VIEWPORT vp = { 0, 0, W, H, 0, 1 };
		g_def->ClearState();
		g_def->UpdateSubresource(g_cb, 0, nullptr, c, 0, 0);
		g_def->OMSetRenderTargets(1, &rtv, nullptr);
		g_def->OMSetBlendState(g_blend, nullptr, 0xffffffff);
		g_def->OMSetDepthStencilState(g_depth, 0);
		g_def->RSSetState(g_rast); g_def->RSSetViewports(1, &vp);
		g_def->IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
		g_def->VSSetShader(g_vs, nullptr, 0); g_def->VSSetConstantBuffers(0, 1, &g_cb);
		g_def->PSSetShader(g_ps, nullptr, 0); g_def->PSSetConstantBuffers(0, 1, &g_cb);
		g_def->PSSetShaderResources(0, 1, &g_tex); g_def->PSSetSamplers(0, 1, &g_samp);
		g_def->Draw(4, 0);
		// a command list leaves the game's own state as it was (RestoreContextState)
		ID3D11CommandList *l = nullptr;
		if (SUCCEEDED(g_def->FinishCommandList(FALSE, &l))) {
			ID3D11DeviceContext *im = nullptr; g_dev->GetImmediateContext(&im);
			im->ExecuteCommandList(l, TRUE);
			im->Release(); l->Release();
		}
		rtv->Release();
	}
	bb->Release();
}

// get_native only: struct return values differ between this compiler and ReShade's, numbers don't.
static void on_present(reshade::api::effect_runtime *rt)
{
	if (g_broken) return;
	IUnknown *u = reinterpret_cast<IUnknown *>(rt->get_native());
	IDXGISwapChain *sc = nullptr;
	if (!u || FAILED(u->QueryInterface(__uuidof(IDXGISwapChain), (void **)&sc))) return;
	if (!init(sc)) { g_broken = true; say("CalcioM TV: Direct3D 11 is not available, nothing is shown"); }
	else {
		// the picture of the game first, so our own picture is never in it
		if (uint32_t nr = shot_wanted()) shoot(rt, nr);
		poll(); if (g_on) draw(sc);
	}
	sc->Release();
}
static void on_gone(reshade::api::effect_runtime *) { drop_all(); }

extern "C" __declspec(dllexport) const char *NAME = "CalcioM TV";
extern "C" __declspec(dllexport) const char *DESCRIPTION = "Shows CalcioM's live table, goals elsewhere and match figures over the game, and takes pictures of goals and cards for CalcioM.";

BOOL APIENTRY DllMain(HMODULE m, DWORD why, LPVOID)
{
	if (why == DLL_PROCESS_ATTACH) {
		if (!reshade::register_addon(m)) return FALSE;
		g_mod = m;
		DWORD n = GetModuleFileNameW(m, g_path, MAX_PATH);
		wchar_t *end = n && n < MAX_PATH ? wcsrchr(g_path, L'\\') : nullptr;
		static const wchar_t TAIL[] = L"\\SiderAddons\\content\\calciom-tv\\bild.bin";
		if (!end || size_t(end - g_path) + sizeof(TAIL) / sizeof(wchar_t) > MAX_PATH) { reshade::unregister_addon(m); return FALSE; }
		memcpy(end, TAIL, sizeof TAIL);
		wcscpy(g_dir, g_path); *(wcsrchr(g_dir, L'\\') + 1) = 0;
		wcscpy(g_req, g_dir); wcscat(g_req, L"shot.req");
		reshade::register_event<reshade::addon_event::reshade_present>(on_present);
		reshade::register_event<reshade::addon_event::destroy_effect_runtime>(on_gone);
	} else if (why == DLL_PROCESS_DETACH) reshade::unregister_addon(m);
	return TRUE;
}
