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

files["spielregeln.txt"] = "verlaengerung=1\r\nelfmeter=1\r\nhinspiel=2:1\r\nwechsel=5\r\nwechsel_vl=1\r\n"
ctx.mis = 0xFFFFFFFF   -- issue 21
local o = ev.set_match_settings(ctx, {})
assert(o.substitutions == 5 and o.extra_time == 0 and o.penalties == 0, "rules stay, no extra time on today's score")
ctx.mis = 0x20000000
o = ev.set_match_settings(ctx, {})
assert(o.extra_time == 1 and o.penalties == 1 and geschrieben[0x20000015] == string.char(2, 1), "first leg written")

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
files["wetter.txt"] = nil
ctx.weather_conditions = nil
assert(ev.set_conditions(ctx, {}) == nil)
print("ok")
