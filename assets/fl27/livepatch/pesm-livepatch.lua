-- CalcioM-LivePatch: changes of the database (Player.bin attributes, line-ups, shirt numbers, formations) reach the RUNNING game, no restart.
-- The converter (FCFL) or CalcioM writes the files into content\pesm-livepatch\ (players.txt, teams.txt); you open the Sider overlay, pick this module and press F7.
-- Everything is written into the game's memory with a check first (right table size, same players in the squad); a failed check writes nothing.
local m = { version = "1.8" }

-- Sider's Lua has no pcall in some builds (PlayerDump has the same shim): fall back to xpcall, then to a plain call
local pcall = pcall
if not pcall then
  if xpcall then
    pcall = function(f, ...)
      local a = { ... }
      return xpcall(function() return f(unpack and unpack(a) or table.unpack(a)) end, function(e) return e end)
    end
  else
    pcall = function(f, ...) return true, f(...) end
  end
end

local KEY_LOAD = 0x76   -- F7
local KEY_SYNC = 0x77   -- F8: write the names the game is showing (regens, Mod Studio)
local BLOCK, IDOFF = 0x17C, 0x30                          -- player table: 380 byte blocks, player id at +0x30
local TOBJ, SQ, NUM, FM1, FM2 = 1680, 0, 330, 784, 944    -- team objects
local ctx_ref, DIR
local RPM, REGIONS, FFI
local STATUS = {}
local pt_cache = { tables = nil }   -- player tables found (and their index), kept until the game moves them
local tb_cache = { base = nil }     -- base of the team array

local LOGO = [[
   ____  _____ ____  __  __
  |  _ \| ____/ ___||  \/  |
  | |_) |  _| \___ \| |\/| |
  |  __/| |___ ___) | |  | |
  |_|   |_____|____/|_|  |_|
      L I V E   P A T C H
]]

local function say(s)
  log("CalcioM-LivePatch: " .. s)
  STATUS[#STATUS + 1] = s
  if #STATUS > 4 then table.remove(STATUS, 1) end
end

do
  local ffi = ffi
  if ffi == nil and type(require) == "function" then local ok, r = pcall(require, "ffi"); if ok then ffi = r end end
  FFI = ffi
  if ffi then
    pcall(ffi.cdef, [[
      void* PL_GetCurrentProcess(void) __asm__("GetCurrentProcess");
      int PL_ReadProcessMemory(void* h, const void* a, void* b, size_t n, size_t* got) __asm__("ReadProcessMemory");
      typedef struct { void* BaseAddress; void* AllocationBase; uint32_t AllocationProtect; uint16_t PartitionId;
                       size_t RegionSize; uint32_t State; uint32_t Protect; uint32_t Type; } PL_MBI;
      size_t PL_VirtualQuery(const void* a, PL_MBI* b, size_t n) __asm__("VirtualQuery");
    ]])
    local okp, proc = pcall(function() return ffi.C.PL_GetCurrentProcess() end)
    if okp and proc then
      local cap, got = 0x10000, ffi.new("size_t[1]")
      local buf = ffi.new("uint8_t[?]", cap)
      RPM = function(addr, len)   -- nil instead of a crash on a bad address
        if type(addr) ~= "number" or addr < 0x10000 or len <= 0 or len > 0x4000000 then return nil end
        if len > cap then cap = len; buf = ffi.new("uint8_t[?]", cap) end
        got[0] = 0
        local r = ffi.C.PL_ReadProcessMemory(proc, ffi.cast("const void*", addr), buf, len, got)
        if r == 0 or tonumber(got[0]) ~= len then return nil end
        return ffi.string(buf, len)
      end
      local mbi = ffi.new("PL_MBI[1]")
      REGIONS = function(min_size)
        local res, addr, sz = {}, 0x10000, ffi.sizeof("PL_MBI")
        while addr < 0x7FFFFFFF0000 and #res < 20000 do
          local r = ffi.C.PL_VirtualQuery(ffi.cast("const void*", addr), mbi, sz)
          if r == 0 then break end
          local b, n = tonumber(ffi.cast("uintptr_t", mbi[0].BaseAddress)), tonumber(mbi[0].RegionSize)
          if not n or n <= 0 then break end
          local pr = mbi[0].Protect
          if mbi[0].State == 0x1000 and (pr == 0x04 or pr == 0x40) and n >= min_size then res[#res + 1] = { b, n } end
          addr = b + n
        end
        return res
      end
    end
  end
end

local function u32(s, o) return memory.unpack("u32", s:sub(o + 1, o + 4)) end
local function unhex(h) return (h:gsub("%x%x", function(x) return string.char(tonumber(x, 16)) end)) end

-- every place in the process where `needle` is found (RAM only, 4 MB at a time)
local function scan(needle, limit)
  local hits, CH, OV = {}, 0x400000, 0x2000
  for _, rg in ipairs(REGIONS(0x1000)) do
    local off = 0
    while off < rg[2] and #hits < limit do
      local s = RPM(rg[1] + off, math.min(CH + OV, rg[2] - off))
      if s then
        local init = 1
        while #hits < limit do
          local h = s:find(needle, init, true)
          if not h then break end
          init = h + 1
          if h - 1 < CH then hits[#hits + 1] = rg[1] + off + h - 1 end
        end
      end
      off = off + CH
    end
  end
  return hits
end

local function readfile(name)
  local f = io.open(DIR .. name, "r")
  if not f then return nil end
  local t = {}
  for l in f:lines() do t[#t + 1] = l end
  f:close()
  return t
end

---------------------------------------------------------------- player attributes
local function id_ok(id)
  return id >= 1 and id <= 1048575 or (id >= 0x10000000 and id < 0xF0000000 and math.floor(id / 1048576) % 256 == 0)
end

local function valid(addr)   -- a block: plausible id at +0x30 and a letter of the name at +0x38
  local b = RPM(addr + IDOFF, 0x20)
  return b ~= nil and id_ok(u32(b, 0)) and b:byte(9) >= 0x20
end

local function find_player_tables(pid, count)
  local found, seen = {}, {}
  for _, base0 in ipairs(scan(memory.pack("u32", pid), 40)) do
    local base = base0 - IDOFF
    if base > 0x10000 and valid(base) and valid(base + BLOCK) and valid(base + 2 * BLOCK) then
      local a = base
      while valid(a - BLOCK) do a = a - BLOCK end
      if not seen[a] then
        seen[a] = true
        local n, b = 0, a
        while n < 1000000 and valid(b) do b = b + BLOCK; n = n + 1 end
        if n == count then found[#found + 1] = { base = a, count = n } end   -- only the table of the whole database, the small ones are something else
      end
    end
  end
  return found
end

local function build_index(t)
  local idx, k = {}, 0
  while k < t.count do
    local n = math.min(t.count - k, 0x20000)
    local s = RPM(t.base + k * BLOCK, n * BLOCK)
    if not s then break end
    for i = 0, n - 1 do idx[u32(s, i * BLOCK + IDOFF)] = t.base + (k + i) * BLOCK end
    k = k + n
  end
  t.index = idx
end

local function load_players()
  local L = readfile("players.txt")
  if not L or #L < 2 then return 0, 0 end
  local count = tonumber(L[1]:match("^COUNT (%d+)"))
  local rows = {}
  for i = 2, #L do
    local a, b, c, d, e = L[i]:match("^(%d+) (%d+) (%d+) (%d+) (%d+)")
    if a then rows[#rows + 1] = { tonumber(a), tonumber(b), tonumber(c), tonumber(d), tonumber(e) } end
  end
  if not count or #rows == 0 then return 0, 0 end
  local tabs = pt_cache.tables
  if tabs then   -- still where it was?
    for _, t in ipairs(tabs) do if not (valid(t.base) and valid(t.base + (t.count - 1) * BLOCK)) then tabs = nil; break end end
  end
  if not tabs then
    tabs = find_player_tables(rows[1][1], count)
    pt_cache.tables = tabs
  end
  if #tabs == 0 then say("player table not found (" .. count .. " players)"); return 0, #rows end
  local written, bad = 0, 0
  for _, t in ipairs(tabs) do
    if not t.index then build_index(t) end
    for _, r in ipairs(rows) do
      local a = t.index[r[1]]
      local b = a and RPM(a + r[2], 4)
      local id = a and RPM(a + IDOFF, 4)
      if b and id and u32(id, 0) == r[1] then
        local v = u32(b, 0)
        local f = math.floor(v / 2 ^ r[3]) % 2 ^ r[4]
        if f ~= r[5] and pcall(memory.write, a + r[2], memory.pack("u32", v - f * 2 ^ r[3] + r[5] * 2 ^ r[3])) then written = written + 1 end
      else
        bad = bad + 1
      end
    end
  end
  return written, bad
end

---------------------------------------------------------------- teams (squad order, shirt numbers, formations)
local function squad_matches(mem, pids)
  local want, n = {}, 0
  for _, p in ipairs(pids) do want[p] = true end
  for j = 0, 39 do
    local p = u32(mem, j * 8)
    if p ~= 0 then n = n + 1; if not want[p] then return false end end
  end
  return n == #pids
end

-- 1.3 (29.11., Kane into St. Pauli live with Fabian): the same team when at least half of the players overlap (a transfer
-- changes a few); a squad slot is [marker u32][pid u32]: a filled slot has the team's marker (that of slot 0), an empty one
-- 0x0000ffff and pid 0. Only players the running game knows may come in (CalcioM sends others as a restart).
local function same_team(mem, pids)
  local want, alt, hit = {}, 0, 0
  for _, p in ipairs(pids) do want[p] = true end
  for j = 0, 39 do
    local p = u32(mem, j * 8)
    if p ~= 0 then alt = alt + 1; if want[p] then hit = hit + 1 end end
  end
  return alt > 0 and hit * 2 >= math.max(alt, #pids)
end
local function write_squad(o, pids)
  local m = RPM(o - 4, 4)
  if not m or #pids > 40 then return false end
  local marker = u32(m, 0)
  if marker == 0xffff or marker == 0 then return false end
  for j = 0, 39 do
    local p = pids[j + 1]
    pcall(memory.write, o + j * 8 - 4, memory.pack("u32", p and marker or 0xffff))
    pcall(memory.write, o + j * 8, memory.pack("u32", p or 0))
  end
  return true
end

-- `nur_plan` (1.8): only the game plan lines (P) are written, squads, numbers and formations stay as they are
local function load_teams(datei, nur_plan)
  local L = readfile(datei or "teams.txt")
  if not L or #L < 2 then return 0, 0 end
  local loc, T, N, FMS, PLAN = nil, {}, {}, {}, {}
  for _, l in ipairs(L) do
    local kind, rest = l:match("^(%a+) (.*)$")
    if kind == "LOC" then
      local r, hx = rest:match("^(%d+) (%x+)")
      loc = { rank = tonumber(r), s = unhex(hx) }
    elseif kind == "T" or kind == "N" then
      local r, tail = rest:match("^(%d+) ?(.*)$")
      local v = {}
      for x in tail:gmatch("%d+") do v[#v + 1] = tonumber(x) end
      if kind == "T" then T[tonumber(r)] = v else N[tonumber(r)] = v end
    elseif kind == "P" then
      local r, w, hx = rest:match("^(%d+) (%d) (%x+)")
      PLAN[#PLAN + 1] = { rank = tonumber(r), which = tonumber(w), s = unhex(hx) }
    elseif kind == "F" then
      local r, w, hx = rest:match("^(%d+) (%d) (%x+)")
      FMS[#FMS + 1] = { rank = tonumber(r), which = tonumber(w), s = unhex(hx) }
    end
  end
  if not loc then return 0, 0 end
  local first
  for r in pairs(T) do if not first or r < first then first = r end end
  if not first then return 0, 0 end
  local base = tb_cache.base
  if base and RPM(base + loc.rank * TOBJ + FM1, #loc.s) ~= loc.s then base = nil end   -- the unpatched locator team must still look the same
  if not base then
    for _, h in ipairs(scan(loc.s, 12)) do
      local b = h - FM1 - loc.rank * TOBJ
      local mem = RPM(b + first * TOBJ + SQ, 40 * 8)
      if mem and same_team(mem, T[first]) then base = b; break end
    end
    tb_cache.base = base
  end
  if not base then say("team table not found (squad of team " .. first .. " does not match)"); return 0, 1 end
  local wrote, skipped = 0, 0
  for r, pids in pairs(T) do
    local o = base + r * TOBJ
    local mem = RPM(o + SQ, 40 * 8)
    local gleich = mem and squad_matches(mem, pids)
    if mem and (gleich or same_team(mem, pids)) then
      if nur_plan then
      elseif gleich then
        for j, p in ipairs(pids) do pcall(memory.write, o + SQ + (j - 1) * 8, memory.pack("u32", p)) end
      elseif not write_squad(o + SQ, pids) then
        say("squad of team " .. r .. " not written (slot marker unknown)")
      end
      if N[r] and not nur_plan then for j, n in ipairs(N[r]) do pcall(memory.write, o + NUM + (j - 1) * 2, memory.pack("u16", n)) end end
      for _, fm in ipairs(FMS) do
        if fm.rank == r and #fm.s == 99 and not nur_plan then pcall(memory.write, o + (fm.which == 1 and FM1 or FM2), fm.s) end
      end
      -- 1.2 (29.11.): the game plan behind each formation: 7 switch bytes at +99, support +140, line +142, compactness +143
      -- (read in game with Fabian); written only when the bytes there look like a game plan (switches 0/1, sliders 1-10)
      for _, pl in ipairs(PLAN) do
        if pl.rank == r and #pl.s == 10 then
          local f = o + (pl.which == 1 and FM1 or FM2)
          local alt, reg = RPM(f + 99, 7), RPM(f + 140, 4)
          local ok = alt and reg and true or false
          if ok then for i = 1, 7 do if alt:byte(i) > 1 then ok = false end end end
          if ok then for _, i in ipairs({ 1, 3, 4 }) do local x = reg:byte(i); if x < 1 or x > 10 then ok = false end end end
          if ok then
            pcall(memory.write, f + 99, pl.s:sub(1, 7))
            pcall(memory.write, f + 140, pl.s:sub(8, 8))
            pcall(memory.write, f + 142, pl.s:sub(9, 10))
          else
            say("game plan of team " .. r .. " not where expected: left as it is")
          end
        end
      end
      wrote = wrote + 1
    else
      skipped = skipped + 1   -- not the same team any more (wrong place in memory): left alone
    end
  end
  return wrote, skipped
end

---------------------------------------------------------------- keys and overlay
local function load_all()
  local t0 = os.clock()
  if not RPM then say("no ffi: nothing loaded"); return end
  local w, b = 0, 0
  local ok, e = pcall(function() local a, c = load_players(); w, b = a, c end)
  if not ok then say("error in player values: " .. tostring(e)) end
  local tw, ts = 0, 0
  ok, e = pcall(function() local a, c = load_teams(); tw, ts = a, c end)
  if not ok then say("error in teams: " .. tostring(e)) end
  say(string.format("loaded: %d player values, %d teams (%d skipped) in %.1f s", w, tw, b + ts, os.clock() - t0))
end

-- The career table, not the database copy: morale at +0x13E is filled in only for the running career (same check as Gaffer).
local function morale_live(base, count)
  local tot, live, k = 0, 0, 0
  while k < math.min(count, 2000) do
    local d = RPM(base + k * BLOCK + 0x13E, 2)
    if not d then break end
    tot = tot + 1
    if math.floor((d:byte(1) + d:byte(2) * 256) / 4) % 128 ~= 0 then live = live + 1 end
    k = k + 5
  end
  return tot > 20 and live >= tot * 0.3
end

local function tabelle_ab(addr)
  if addr < 0x10000 or not (valid(addr) and valid(addr + BLOCK)) then return nil end
  local a = addr
  while valid(a - BLOCK) do a = a - BLOCK end
  local n, b = 0, a
  while n < 1000000 and valid(b) do b = b + BLOCK; n = n + 1 end
  if n < 1000 then return nil end
  return a, n, morale_live(a, n)
end

local function dump_live()
  if not RPM then say("no ffi: no player dump"); return end
  say("reading the names the game is showing")
  local best, seen = nil, {}
  local seeds = { "Erling Haaland", "Lionel Messi", "Cristiano Ronaldo", "Kylian Mbapp", "Mohamed Salah" }
  for _, name in ipairs(seeds) do
    for _, hit in ipairs(scan(name, 12)) do
      local base, n, live = tabelle_ab(hit - 0x38)
      if base and not seen[base] then
        seen[base] = true
        local key = (live and 10000000 or 0) + n
        if not best or key > best.key then best = { base = base, n = n, live = live, key = key } end
      end
    end
    if best and best.live then break end
  end
  if not best or not best.live then say("career table not found: open the master league career, then F8"); return end
  local acc = ctx_ref.sider_dir
  if FFI then
    pcall(FFI.cdef, [[ int CM_CreateDirectoryA(const char*, void*) __asm__("CreateDirectoryA"); ]])
    for part in ("content\\pesm-livepatch"):gmatch("[^\\]+") do
      acc = acc .. part .. "\\"
      pcall(function() FFI.C.CM_CreateDirectoryA(acc, nil) end)
    end
  end
  local f = io.open(DIR .. "spieler_live.bin", "wb")
  if not f then say("cannot write spieler_live.bin"); return end
  local i, wrote = 0, 0
  while i < best.n do
    local c = math.min(64, best.n - i)
    local s = RPM(best.base + i * BLOCK, c * BLOCK)
    if not s or #s ~= c * BLOCK then break end
    f:write(s)
    wrote = wrote + c
    i = i + c
  end
  f:close()
  local mf = io.open(DIR .. "spieler_live.meta", "w")
  if mf then mf:write(string.format("live=1\ncount=%d\n", wrote)); mf:close() end
  say(string.format("player dump: %d names. In CalcioM: Settings, Football Life, take the names.", wrote))
end

function m.key_down(ctx, vkey)
  local k = tonumber(vkey)
  if k == KEY_LOAD then load_all() end
  if k == KEY_SYNC then dump_live() end
end

-- 1.8 (Fabian 15.12.: "the half-time change must come by itself, without F7"): CalcioM writes halbzeit.txt (a stamp,
-- the locator, the opponent's squad for the check and his game plan lines). Once per stamp, when the match clock has stood
-- still for 2 s between 45:00 and 59:59 (the break, or a stoppage early in the second half), only his game plan is
-- written into the team object, with the same checks as F7. Nothing else of the file is used.
local HZ = { stempel = nil, uhr = nil, seit = 0, pruef = -10 }
local function halbzeit_frame(ctx)
  local t = os.clock()
  if t - HZ.pruef < 1.0 then return end
  HZ.pruef = t
  local st = match and match.stats and match.stats()
  if not st then return end
  local mi, se = st.clock_minutes or 0, st.clock_seconds or 0
  local uhr = mi * 60 + se
  if uhr ~= HZ.uhr then HZ.uhr = uhr; HZ.seit = t; return end
  if mi < 45 or mi >= 60 or t - HZ.seit < 2 or not RPM then return end
  local L = readfile("halbzeit.txt")
  local stempel = L and L[1] and L[1]:match("^HZ (%S+)")
  if not stempel or stempel == HZ.stempel then return end
  HZ.stempel = stempel
  local ok, e = pcall(function()
    local w, sk = load_teams("halbzeit.txt", true)
    say(string.format("half-time plan %s at %d:%02d: %d team(s), %d skipped", stempel, mi, se, w, sk))
  end)
  if not ok then say("error in the half-time plan: " .. tostring(e)) end
end

local pending_t, pending_txt = -10, ""
local function pending()
  if os.clock() - pending_t > 2 then
    pending_t = os.clock()
    local p, t = readfile("players.txt"), readfile("teams.txt")
    local np = p and math.max(0, #p - 1) or 0
    local nt = 0
    for _, l in ipairs(t or {}) do if l:sub(1, 2) == "T " then nt = nt + 1 end end
    pending_txt = string.format("Ready to load: %d player values, %d teams", np, nt)
  end
  return pending_txt
end

function m.overlay_on(ctx)
  local s = LOGO
  s = s .. "\n Load changes into the running game - no restart\n"
  s = s .. "\n 1. Change and write in the manager (CalcioM) or in the FCFL converter."
  s = s .. "\n 2. Here, in the main menu, press  F7."
  s = s .. "\n 3. Close the overlay (Space) and start your match as usual."
  s = s .. "\n    The changes are there at once.\n"
  s = s .. "\n Live: line-ups, shirt numbers, formations, game plan, attributes."
  s = s .. "\n Live too: transfers between clubs the game knows (1.3)."
  s = s .. "\n Needs a restart: skills, positions, names, brand-new players."
  s = s .. "\n The opponent's half-time change comes by itself in the break (1.8)."
  s = s .. "\n F8 saves the names this career is showing."
  s = s .. "\n Then in CalcioM: Settings, Football Life, Take player names from the game."
  s = s .. "\n Quit FL27 before the next match so those names load.\n"
  s = s .. "\n " .. pending()
  for _, l in ipairs(STATUS) do s = s .. "\n " .. l end
  return s
end

-- Match rules from CalcioM (flw\spielregeln.txt, idea after BlankState222's two_legs, written anew): first legs end
-- after 90 minutes, a single knock-out match and (1.6) a second leg get extra time and penalties when level.
-- Without the file the game's own choice stays.
-- 1.6 (community 02.12.): the second leg knows the first. PES has its own two-leg rule in the match info (ctx.mis):
-- +0x15 the first-leg goals of the CURRENT away team, +0x16 of the current home team, +0x2d/+0x2e away goals (normal /
-- extra time). Filled in, the game plays extra time and penalties only when the AGGREGATE is level, and ends the match
-- after 90 minutes when it is decided. Facts after BlankState222's two_legs module (credit), code written anew.
-- CalcioM writes "hinspiel=<goals of the first leg's home team>:<its away team>" (first-leg home = today's away team).
-- The structure is not reset between matches: every CalcioM match writes it (0:0 without a first leg), and the first
-- match without CalcioM's file after one of ours sets it back to 0:0.
local LEG = { gesetzt = false }
local function mis_adresse(ctx)
  local p = ctx.mis
  if p == nil then return nil end
  if type(p) == "number" then return p end
  local hx = tostring(p):match("0x(%x+)")
  return hx and tonumber(hx, 16) or nil
end
local function hinspiel_schreiben(ctx, gast_hin, heim_hin)
  local a = mis_adresse(ctx)
  if not a or a < 0x10000 then log("CalcioM-LivePatch: no match info (ctx.mis), first leg not written") return end
  local function tor(x) x = math.floor(tonumber(x) or 0) if x < 0 then return 0 elseif x > 99 then return 99 end return x end
  memory.write(a + 0x15, string.char(tor(gast_hin), tor(heim_hin)))
  memory.write(a + 0x2d, "\0\0")
  LEG.gesetzt = (tor(gast_hin) + tor(heim_hin)) > 0
end
function m.set_match_settings(ctx, options)
  local f = io.open((ctx.sider_dir or "") .. "flw\\spielregeln.txt", "r")
  if not f then
    -- not CalcioM's match: a first leg of ours must not stay behind for it
    if LEG.gesetzt then hinspiel_schreiben(ctx, 0, 0) log("CalcioM-LivePatch: first leg of the last match taken back") end
    return nil
  end
  local txt = f:read("*a") or ""
  f:close()
  local hh, ha = string.match(txt, "hinspiel=(%d+):(%d+)")
  -- the first leg's home team plays away today: its goals go to +0x15 (current away team)
  hinspiel_schreiben(ctx, hh or 0, ha or 0)
  if hh then log(string.format("CalcioM-LivePatch: second leg, first leg %s:%s (today's away team first)", hh, ha)) end
  local et = string.match(txt, "verlaengerung=(%d)")
  local pen = string.match(txt, "elfmeter=(%d)")
  if et then options.extra_time = tonumber(et) end
  if pen then options.penalties = tonumber(pen) end
  local ws = string.match(txt, "wechsel=(%d+)")
  local wv = string.match(txt, "wechsel_vl=(%d+)")
  if ws then options.substitutions = tonumber(ws) end
  if wv then options.substitutions_in_extra_time = tonumber(wv) end
  return options
end

-- Competition look from CalcioM (flw\wettbewerb.txt, first number = tournament id): in exhibition matches (tid 65535)
-- the modules see CalcioM's competition. Two ways, both only while the file is there:
--  1. CommonLib's tid_same_league answers with it (entrance, scoreboards, referee, ball, sleeve badge ask that).
--  2. 1.4: ctx.tournament_id itself is set at team selection and before every file the game loads, so the modules
--     that only read ctx.tournament_id follow too (competition kits, trophy scenes, chants, ball boys, intro).
--     Only 65535 is replaced: real FL27 competitions, Master League and edit mode (0) stay untouched.
-- Optional research line "spiel=<competition id>" (Competition.bin id): also written into the game's own match info
-- (first int and +0x84, idea after mochnaufals' CustomExhibitionMatch for PES 2021, written anew) for title,
-- commentary and trophy. Off unless the line is there.
local WB = { tid = nil, spiel = nil, gelesen = -10 }
local function wettbewerb_lesen(ctx)
  local f = io.open((ctx.sider_dir or "") .. "flw\\wettbewerb.txt", "r")
  if not f then WB.tid, WB.spiel = nil, nil return end
  local t = f:read("*a") or ""
  f:close()
  WB.tid = tonumber(string.match(t, "^%s*(%d+)"))
  WB.spiel = tonumber(string.match(t, "spiel%s*=%s*(%d+)"))
end
local function wettbewerb(ctx)
  wettbewerb_lesen(ctx)
  return WB.tid
end

-- 1.7 (Reddit 07.12.): also tried again at team selection, so the hook is in when CommonLib is loaded after this
-- module in sider.ini; the log says once whether it worked (the first thing to check when scoreboards don't change).
local function wettbewerb_einhaengen(ctx)
  local cl = ctx.common_lib
  if type(cl) ~= "table" or type(cl.tid_same_league) ~= "function" then
    if not WB.ohne_cl_gemeldet then
      WB.ohne_cl_gemeldet = true
      log("CalcioM-LivePatch: CommonLib not loaded (yet), competition look only via the tournament id")
    end
    return
  end
  if cl.pesm_wettbewerb then return end
  local alt = cl.tid_same_league
  cl.tid_same_league = function(home, away) return wettbewerb(ctx) or alt(home, away) end
  cl.pesm_wettbewerb = true
  log("CalcioM-LivePatch: competition look hooked into CommonLib")
end

local AUS = 65535
local function spielnummer(ctx)
  if not WB.spiel or not FFI or not ctx.mis then return end
  local ok, e = pcall(function()
    local a = tonumber(("%p"):format(ctx.mis))
    if not a or a == 0 then return end
    local p0, p1 = FFI.cast("int*", a), FFI.cast("int*", a + 0x84)
    -- check first: both places hold the same plausible competition id (-1 .. 1023), else nothing is written
    if p0[0] ~= p1[0] or p0[0] < -1 or p0[0] > 1023 then
      log(string.format("CalcioM-LivePatch: match info looks different (%d/%d), competition id not written", p0[0], p1[0]))
      return
    end
    p0[0], p1[0] = WB.spiel, WB.spiel
  end)
  if not ok then log("CalcioM-LivePatch: competition id not written: " .. tostring(e)) end
end
local function turnier_setzen(ctx)
  if ctx.tournament_id ~= AUS and ctx.tournament_id ~= WB.tid then return end
  if not WB.tid then return end
  if ctx.tournament_id ~= WB.tid then
    log(string.format("CalcioM-LivePatch: exhibition shows competition %d", WB.tid))
    ctx.tournament_id = WB.tid
    WB.gesetzt = WB.tid
  end
  spielnummer(ctx)
end
function m.set_teams(ctx, home, away)
  wettbewerb_einhaengen(ctx)
  wettbewerb_lesen(ctx)
  -- a number we set ourselves in an earlier match counts as exhibition (in case Sider keeps it)
  if WB.gesetzt and ctx.tournament_id == WB.gesetzt then ctx.tournament_id = AUS end
  WB.gesetzt = nil
  if ctx.tournament_id == AUS then turnier_setzen(ctx) end
end
function m.make_key(ctx, filename)
  if WB.tid and ctx.tournament_id == AUS then turnier_setzen(ctx) end
  return nil
end

function m.init(ctx)
  wettbewerb_einhaengen(ctx)
  ctx_ref = ctx
  ctx.pesm_livepatch_laden = load_all   -- the direct-start module calls it when the side selection is left (no F7 needed)
  DIR = ctx.sider_dir .. "content\\pesm-livepatch\\"
  ctx.register("set_match_settings", m.set_match_settings)
  ctx.register("set_teams", m.set_teams)
  ctx.register("livecpk_make_key", m.make_key)
  ctx.register("key_down", m.key_down)
  ctx.register("overlay_on", m.overlay_on)
  ctx.register("display_frame", halbzeit_frame)
  for _, n in ipairs({ "players.txt", "teams.txt", "halbzeit.txt" }) do   -- the game has just loaded the files as they are: older patches are in them already
    local f = io.open(DIR .. n, "w")
    if f then f:close() end
  end
  log(string.format("CalcioM-LivePatch %s: ready (F7 load, F8 player names), ffi %s", m.version, RPM and "ok" or "MISSING"))
end

return m
