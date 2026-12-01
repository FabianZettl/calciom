// Test window for calciom-tv.addon64 without the game: clears a D3D11 window in pitch green for 20 s. Run it next to ReShade's dxgi.dll.
#include <windows.h>
#include <d3d11.h>
int WINAPI WinMain(HINSTANCE i, HINSTANCE, LPSTR, int)
{
	WNDCLASSA c = {}; c.lpfnWndProc = DefWindowProcA; c.hInstance = i; c.lpszClassName = "t"; RegisterClassA(&c);
	HWND w = CreateWindowA("t", "t", WS_POPUP | WS_VISIBLE, 0, 0, 1920, 1080, 0, 0, i, 0);
	DXGI_SWAP_CHAIN_DESC d = {}; d.BufferDesc = { 1920, 1080, { 60, 1 }, DXGI_FORMAT_R8G8B8A8_UNORM }; d.SampleDesc.Count = 1;
	d.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT; d.BufferCount = 2; d.OutputWindow = w; d.Windowed = TRUE;
	IDXGISwapChain *s; ID3D11Device *dev; ID3D11DeviceContext *x;
	if (FAILED(D3D11CreateDeviceAndSwapChain(0, D3D_DRIVER_TYPE_HARDWARE, 0, 0, 0, 0, D3D11_SDK_VERSION, &d, &s, &dev, 0, &x))) return 1;
	ULONGLONG t0 = GetTickCount64();
	while (GetTickCount64() - t0 < 20000) {
		MSG m; while (PeekMessageA(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageA(&m);
		ID3D11Texture2D *b; ID3D11RenderTargetView *r; s->GetBuffer(0, __uuidof(ID3D11Texture2D), (void **)&b); dev->CreateRenderTargetView(b, 0, &r);
		float g[4] = { 0.16f, 0.42f, 0.18f, 1 }; x->ClearRenderTargetView(r, g); r->Release(); b->Release();
		// after the resize at 12 s everything the add-on holds must be gone, or ResizeBuffers fails
		static bool done; if (!done && GetTickCount64() - t0 > 12000) { done = true; HRESULT h = s->ResizeBuffers(2, 1600, 900, DXGI_FORMAT_R8G8B8A8_UNORM, 0); if (FAILED(h)) return 2; }
		if (FAILED(s->Present(1, 0))) return 3;
	}
	return 0;
}
