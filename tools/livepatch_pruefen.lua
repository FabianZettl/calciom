-- Self-check of the LivePatch module outside the game: luajit tools/livepatch_pruefen.lua
local files = {}
io.open = function(p, mode)
  if mode == "w" then return { write = function() end, close = function() end } end
  local t = files[p:match("([^\\/]+)$")]
  return t and { read = function() return t end, close = function() end, lines = function() return t:gmatch("[^\n]+") end } or nil
end
log = function() end
local geschrieben = {}
memory = { write = function(a, b) if a > 0x7FFFFFFF0000 or a < 0x10000 then error("VirtualProtect failed") end geschrieben[a] = b end,
  read = function() return "" end, unpack = function() return 0 end }
local ev = {}
local ctx = { sider_dir = "S\\", register = function(n, f) ev[n] = f end, tournament_id = "65535" }
local m = dofile("assets/fl27/livepatch/pesm-livepatch.lua")
m.init(ctx)
assert(ev.display_frame == nil and ev.set_teams and ev.key_down, "no switch file: no display_frame, the rest registered")
files["halbzeitplan.txt"] = "an=0\r\n"
m.init(ctx)
assert(ev.display_frame == nil, "half-time plan off: no display_frame")
files["halbzeitplan.txt"] = "an=1\r\n"
m.init(ctx)
assert(type(ev.display_frame) == "function", "half-time plan on: display_frame registered")

files["spielregeln.txt"] = "verlaengerung=1\r\nelfmeter=1\r\nhinspiel=2:1\r\nwechsel=5\r\nwechsel_vl=1\r\n"
ctx.mis = 0xFFFFFFFF   -- issue 21
local o = ev.set_match_settings(ctx, {})
assert(o.substitutions == 5 and o.extra_time == 0 and o.penalties == 0, "rules stay, no extra time on today's score")
ctx.mis = 0x20000000
o = ev.set_match_settings(ctx, {})
assert(o.extra_time == 1 and o.penalties == 1 and geschrieben[0x20000015] == string.char(2, 1), "first leg written")

-- a level second leg ended after 90 minutes: Sider hands over a pointer above 4 GB (sider.log), and LuaJIT on Windows
-- reads a number with a base in 32 bits only
local zahl = tonumber
tonumber = function(x, basis) local n = zahl(x, basis) return basis and n and math.min(n, 0xFFFFFFFF) or n end
ctx.mis = "userdata: 0x7ff5fd8f5970"
o = ev.set_match_settings(ctx, {})
assert(o.extra_time == 1 and o.penalties == 1, "second leg: extra time and penalties stay on")
assert(geschrieben[0x7ff5fd8f5985] == string.char(2, 1), "first leg written above 4 GB")
ev.after_set_conditions(ctx)
assert(geschrieben[0x7ff5fd8f599c] == nil, "asked itself: nothing written after it")
-- another module above us answered and cleared the first leg: CalcioM's rules go in afterwards
geschrieben = { [0x7ff5fd8f5985] = "\0\0" }
ev.after_set_conditions(ctx)
assert(geschrieben[0x7ff5fd8f5985] == string.char(2, 1) and geschrieben[0x7ff5fd8f599c] == "\1" and geschrieben[0x7ff5fd8f599f] == "\1", "first leg, extra time, penalties")
assert(geschrieben[0x7ff5fd8f59a1] == "\5" and geschrieben[0x7ff5fd8f59a2] == "\1", "substitutions")
-- a match without CalcioM: the other module's choice stays
files["spielregeln.txt"], geschrieben = nil, {}
ev.after_set_conditions(ctx)
ev.after_set_conditions(ctx)
assert(geschrieben[0x7ff5fd8f5985] == "\0\0" and geschrieben[0x7ff5fd8f599c] == nil, "only our first leg is taken back")
tonumber = zahl

files["wettbewerb.txt"] = "2\r\n"
files["wetter.txt"] = "wetter=rainy\r\ntageszeit=nacht\r\n"
ctx.weather_conditions = { set_conditions = function(_, x) x.timeofday = 0 return x end }
ev.set_teams(ctx, 1, 2)
assert(ctx.tournament_id == 2, "competition set from a text id")
o = ctx.weather_conditions.set_conditions(ctx, {}, "StadiumServer")
assert(o.timeofday == 1 and o.weather == 1 and o.weather_effects == 2, "night and rain on top of weather.lua")
assert(ev.set_conditions(ctx, {}) == nil)
files["wetter.txt"] = "wetter=spiel\r\ntageszeit=spiel\r\n"
assert(ctx.weather_conditions.set_conditions(ctx, {}, "StadiumServer").timeofday == 0, "the game's own choice")

-- 1.11: the file as game.rs `tageszeit_wahl_bis_zur_datei` expects it -> what FL27 gets, asked again and again
local function runde(stadiums, start)
  local x = { timeofday = start or 0 }
  local eigen = ev.set_conditions(ctx, x)
  if eigen then return eigen.timeofday end
  if not stadiums then return x.timeofday end
  x = ctx.weather_conditions.set_conditions(ctx, x, "StadiumServer")
  local w = ctx.forced_weather and ctx.forced_weather.Time_of_day   -- stadiums.lua: the stadium's force_weather.ini comes last
  if w then x.timeofday = w == "Night" and 1 or 0 end
  return x.timeofday
end
local NACHT, TAG = "wetter=sunny\r\ntageszeit=nacht\r\nfest=1\r\n", "wetter=sunny\r\ntageszeit=tag\r\nfest=1\r\n"
local AUTO = "wetter=sunny\r\ntageszeit=nacht\r\n"
for _ = 1, 4 do
  files["wetter.txt"] = NACHT
  assert(runde(true) == 1, "night by hand")
  ctx.forced_weather = { Time_of_day = "Day", Season = "Summer" }
  assert(runde(true) == 1 and ctx.forced_weather.Season == "Summer", "night by hand wins over the stadium, its season stays")
  files["wetter.txt"], ctx.forced_weather = TAG, { Time_of_day = "Night" }
  assert(runde(true, 1) == 0, "day by hand wins over the stadium")
  files["wetter.txt"], ctx.forced_weather = AUTO, nil
  assert(runde(true) == 1, "by the kick-off")
  ctx.forced_weather = { Time_of_day = "Day" }
  assert(runde(true) == 0, "by the kick-off: the stadium's wish stays")
  ctx.forced_weather = nil
end
-- the log says what was wanted and what FL27 has, once per change
local zeilen = {}
log = function(s) zeilen[#zeilen + 1] = s end
ctx.timeofday = 0
ev.after_set_conditions(ctx)
ev.after_set_conditions(ctx)
assert(#zeilen == 1 and zeilen[1]:find("wanted 1, FL27 has 0", 1, true))
log = function() end
-- nobody asks weather.lua (no stadiums.lua, or another pack's): from the second question on the choice holds
files["wetter.txt"] = NACHT
runde(false)
for _ = 1, 3 do assert(runde(false) == 1, "night without stadiums.lua") end

-- 1.14: an exhibition asks for the "Pes" graphics, a Champions League scoreboard folder only has the "Ucl" ones
local L = "common\\menu\\licence\\"
local SB = "content\\scoreboards\\UEFA\\UEFA Champions League\\" .. L
local da = {}
local oeffnen = io.open
io.open = function(p, mode) if p:find("scoreboards", 1, true) then return da[p] and { close = function() end } or nil end return oeffnen(p, mode) end
for _, n in ipairs({ "game2dUcl.bin", "game2dUclEnter.bin", "licenceTextureUcl.bin", "resultTeamRecordUcl.bin" }) do da["S\\" .. SB .. n] = true end
assert(ev.livecpk_rewrite(ctx, L .. "game2dPes.bin") == nil, "no scoreboard chosen yet")
ctx.scoreboard_server = { active_scoreboard = "UEFA\\UEFA Champions League" }
assert(ev.livecpk_rewrite(ctx, L .. "game2dPes.bin") == L .. "game2dUcl.bin")
assert(ev.livecpk_rewrite(ctx, L .. "game2dPesEnter.bin") == L .. "game2dUclEnter.bin")
assert(ev.livecpk_rewrite(ctx, L .. "licenceTexturePes.bin") == L .. "licenceTextureUcl.bin")
for _, n in ipairs({ L .. "game2dPesPk.bin", L .. "resultTeamRecordPes.bin", L .. "game2dUcl.bin", "common\\menu\\general\\game2d.bin" }) do
  assert(ev.livecpk_rewrite(ctx, n) == nil, n .. " stays")
end
da["S\\" .. SB .. "game2dPes.bin"] = true
assert(ev.livecpk_rewrite(ctx, L .. "game2dPes.bin") == nil, "the folder has the file FL27 asks for")
da["S\\" .. SB .. "game2dPes.bin"] = nil

-- a friendly after a competition match, FL27 still open: without the file the exhibition look is back everywhere
ctx.common_lib = { tid_same_league = function() return nil end }
ev.set_teams(ctx, 1, 2)
assert(ctx.common_lib.tid_same_league(1, 2) == 2 and ctx.tournament_id == 2)
files["wettbewerb.txt"] = nil
ev.set_teams(ctx, 1, 2)
assert(ctx.common_lib.tid_same_league(1, 2) == nil and ctx.tournament_id == 65535, "no file: exhibition")
assert(ev.livecpk_rewrite(ctx, L .. "game2dPes.bin") == nil, "no CalcioM competition: FL27's own choice")

files["wetter.txt"] = nil
ctx.weather_conditions = nil
assert(ev.set_conditions(ctx, {}) == nil)

-- 1.15: "Fluid Formation" of the own team, in a made-up memory: two teams, the squad as in fluid.txt
local ffi = require("ffi")
local groesse, satz = 0x2000, string.char(0, 1, 1, 2, 3, 4, 5, 5, 9, 10, 12) .. string.rep("\20", 22)
local puffer = ffi.new("uint8_t[?]", groesse)
local basis = tonumber(ffi.cast("uintptr_t", puffer)) + 8
local function setzen(ab, s) ffi.copy(puffer + 8 + ab, s, #s) end
local function u4(x) return string.char(x % 256, math.floor(x / 256) % 256, 0, 0) end
setzen(784, string.rep("\7", 99))
local spieler = {}
for i = 1, 14 do spieler[i] = 500 + i; setzen(1680 + (i - 1) * 8, u4(500 + i)) end
ffi.cdef[[ typedef struct { void* a; void* b; uint32_t c; uint16_t d; size_t n; uint32_t s; uint32_t p; uint32_t t; } PRUEF_MBI; ]]
local echt = ffi
local C = { PL_GetCurrentProcess = function() return echt.cast("void*", 1) end,
  PL_ReadProcessMemory = function(_, a, b, n, got)
    local ab = tonumber(echt.cast("uintptr_t", a)) - basis + 8
    if ab < 0 or ab + n > groesse then return 0 end
    echt.copy(b, puffer + ab, n) got[0] = n return 1 end,
  PL_VirtualQuery = function(a, b)
    if tonumber(echt.cast("uintptr_t", a)) > basis then return 0 end
    b[0].BaseAddress, b[0].RegionSize, b[0].State, b[0].Protect = echt.cast("void*", basis - 8), groesse, 0x1000, 4
    return 1 end }
_G.ffi = setmetatable({ C = C }, { __index = echt })
memory.unpack = function(_, s) local a, b, c, d = s:byte(1, 4) return a + b * 256 + c * 65536 + d * 16777216 end
memory.write = function(a, s) setzen(a - basis, s) end
files["fluid.txt"] = "LOC 0 " .. string.rep("07", 99) .. "\nT 1 " .. table.concat(spieler, " ") .. "\n"
local ev2 = {}
dofile("assets/fl27/livepatch/pesm-livepatch.lua").init({ sider_dir = "S\\", register = function(n, f) ev2[n] = f end })
local A, B = 1680 + 784, 1680 + 944
local FLOW = "common\\script\\flow\\Exhibition\\ExhibiChangeCompeDesignKind.json"
local function fluid(s1, s2, s3, vorher, datei)
  setzen(A, s1 .. s2 .. s3) setzen(B, s1 .. s2 .. s3) setzen(A + 156, string.char(vorher)) setzen(B + 156, "\0")
  ev2.livecpk_make_key({}, datei or FLOW)
  assert(puffer[8 + B + 156] == 0, "Plan B stays")
  return puffer[8 + A + 156]
end
local anders = satz:sub(1, 8) .. "\6" .. satz:sub(10)
local versetzt = satz:sub(1, 32) .. "\21"
assert(fluid(satz, satz, anders, 0) == 1, "other formation against the ball: on")
assert(fluid(satz, anders, satz, 0) == 1, "with the ball: on")
assert(fluid(satz, satz, versetzt, 0) == 1, "only a place moved: on")
assert(fluid(satz, satz, satz, 1) == 0, "three equal sets: off")
assert(fluid(satz, satz, anders, 0, "common\\other.json") == 0, "any other file: nothing")
assert(fluid(satz, satz, anders, 7) == 7, "not a switch there: left alone")
assert(fluid(satz, satz, "\99" .. satz:sub(2), 0) == 0, "no formation there: left alone")
for i = 1, 14 do setzen(1680 + (i - 1) * 8, u4(900 + i)) end
assert(fluid(satz, satz, anders, 0) == 0, "another squad there: left alone")
print("ok")
