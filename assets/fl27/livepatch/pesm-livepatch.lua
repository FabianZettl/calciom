-- CalcioM-LivePatch: changes of the database (Player.bin attributes, line-ups, shirt numbers, formations) reach the RUNNING game, no restart.
-- The converter (FCFL) or CalcioM writes the files into content\pesm-livepatch\ (players.txt, teams.txt); you open the Sider overlay, pick this module and press F7.
-- Everything is written into the game's memory with a check first (right table size, same players in the squad); a failed check writes nothing.
local m = { version = "1.15" }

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
-- 0x0000ffff and pid 0.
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

-- 1.13 (28.12.: only 6 on the bench in the UEFA Super Cup): the team object also holds HOW MANY players the squad has, the
-- low 7 bits of the byte at +726, set when FL27 loads its database. The line-up screens stop there, so a squad that grew
-- live (17 at the start, 23 now) shows only its first 17. `liste`: { address, byte, filled slots before, players now }.
-- Written only with flw\kaderzahl_schreiben.txt, and only when the byte fits the slots in most teams (else it is not that field).
local ZAHL = 726
local function kaderzahl(liste, an)
  local passt, anders, neu = 0, 0, 0
  for _, k in ipairs(liste) do
    if k[2] % 128 == k[3] then passt = passt + 1 end
    if k[2] % 128 ~= k[4] then anders = anders + 1 end
  end
  local sicher = passt * 2 > #liste
  if an and sicher then
    for _, k in ipairs(liste) do
      if k[2] % 128 ~= k[4] and k[4] >= 11 and k[4] <= 40 and pcall(memory.write, k[1], string.char(k[2] - k[2] % 128 + k[4])) then neu = neu + 1 end
    end
  end
  return string.format("squad count: fits the slots in %d of %d teams, differs from the new squad in %d, %s", passt, #liste, anders,
    not an and "switched off, nothing written" or sicher and ("written in " .. neu) or "not the expected field, nothing written")
end

-- 1.15: "Fluid Formation" is the byte at +156 of a plan. The database has no field for it, so FL27 starts with it off, and
-- for a side a person controls it then ignores the sets with and against the ball. On when the three sets differ (each 11
-- position codes, then 11 places), else off; read from what the game holds now. Only Plan A, the one CalcioM writes.
local function fluid_setzen(f)
  local s, alt = RPM(f, 99), RPM(f + 156, 1)
  if not s or not alt or alt:byte(1) > 1 then say("fluid formation: not where expected, left as it is") return end
  for i = 0, 2 do for j = 1, 11 do if s:byte(i * 33 + j) > 12 then say("fluid formation: no formation there, left as it is") return end end end
  local an = s:sub(1, 33) ~= s:sub(34, 66) or s:sub(1, 33) ~= s:sub(67, 99)
  local ok = pcall(memory.write, f + 156, an and "\1" or "\0")
  say("fluid formation " .. (not ok and "not written" or an and "on" or "off"))
end

-- `nur_plan` (1.8): only the game plan lines (P) are written, squads, numbers and formations stay as they are
-- `fluid` (1.15, with nur_plan): the teams of the file get their fluid formation switch
local function load_teams(datei, nur_plan, fluid)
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
  local wrote, skipped, zahlen = 0, 0, {}
  for r, pids in pairs(T) do
    local o = base + r * TOBJ
    local mem = RPM(o + SQ, 40 * 8)
    local gleich = mem and squad_matches(mem, pids)
    if mem and (gleich or same_team(mem, pids)) then
      local z, voll = RPM(o + ZAHL, 1), 0
      for j = 0, 39 do if u32(mem, j * 8) ~= 0 then voll = voll + 1 end end
      if z and not nur_plan then zahlen[#zahlen + 1] = { o + ZAHL, z:byte(1), voll, #pids } end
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
      if fluid then fluid_setzen(o + FM1) end
      wrote = wrote + 1
    else
      skipped = skipped + 1   -- not the same team any more (wrong place in memory): left alone
    end
  end
  if #zahlen > 0 then
    local f = io.open(DIR .. "..\\..\\flw\\kaderzahl_schreiben.txt", "r")
    if f then f:close() end
    say(kaderzahl(zahlen, f ~= nil))
  end
  return wrote, skipped
end

-- fluid.txt (locator and squad of the own team, written before every match) stays over a start of FL27, unlike teams.txt
local function load_fluid()
  if not RPM then return end
  local ok, e = pcall(load_teams, "fluid.txt", true, true)
  if not ok then say("error in the fluid formation: " .. tostring(e)) end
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
  load_fluid()   -- after the formations
  say(string.format("loaded: %d player values, %d teams (%d skipped) in %.1f s", w, tw, b + ts, os.clock() - t0))
end

function m.key_down(ctx, vkey)
  if tonumber(vkey) == KEY_LOAD then load_all() end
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
  s = s .. "\n Live too: transfers."
  s = s .. "\n Needs a restart: skills, positions, names."
  s = s .. "\n The opponent's half-time change comes by itself in the break (1.8).\n"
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
  local a = p
  if type(p) ~= "number" then
    local hx = tostring(p):match("0x(%x+)")
    -- 1.12: in halves. On Windows LuaJIT reads a number with a base in 32 bits only: every address above 4 GB came out as
    -- 0xFFFFFFFF, the first leg was never written and a second leg ended without extra time and penalties.
    a = hx and tonumber(hx:sub(-8), 16) + (tonumber(hx:sub(1, -9), 16) or 0) * 2 ^ 32
  end
  -- 1.9 (GitHub issue 21): on some Windows setups it is 0xFFFFFFFF, which means "none" and is no address
  if not a or a < 0x10000 or a == 0xFFFFFFFF or a >= 0x7FFFFFFF0000 then return nil end
  return a
end
local function hinspiel_schreiben(ctx, gast_hin, heim_hin)
  local a = mis_adresse(ctx)
  if not a then log("CalcioM-LivePatch: no match info (ctx.mis = " .. tostring(ctx.mis) .. "), first leg not written") return false end
  local function tor(x) x = math.floor(tonumber(x) or 0) if x < 0 then return 0 elseif x > 99 then return 99 end return x end
  local ok, e = pcall(function()
    memory.write(a + 0x15, string.char(tor(gast_hin), tor(heim_hin)))
    memory.write(a + 0x2d, "\0\0")
  end)
  if not ok then log("CalcioM-LivePatch: first leg not written: " .. tostring(e)) return false end
  LEG.gesetzt = (tor(gast_hin) + tor(heim_hin)) > 0
  return true
end
local gefragt = false
function m.set_match_settings(ctx, options)
  gefragt = true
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
  local geschrieben = hinspiel_schreiben(ctx, hh or 0, ha or 0)
  if hh and geschrieben then log(string.format("CalcioM-LivePatch: second leg, first leg %s:%s (today's away team first)", hh, ha)) end
  local et = string.match(txt, "verlaengerung=(%d)")
  local pen = string.match(txt, "elfmeter=(%d)")
  -- without the first leg the game would go by today's score alone: 90 minutes, and CalcioM settles the tie itself
  if hh and not geschrieben then et, pen = "0", "0" end
  if et then options.extra_time = tonumber(et) end
  if pen then options.penalties = tonumber(pen) end
  local ws = string.match(txt, "wechsel=(%d+)")
  local wv = string.match(txt, "wechsel_vl=(%d+)")
  if ws then options.substitutions = tonumber(ws) end
  if wv then options.substitutions_in_extra_time = tonumber(wv) end
  return options
end

-- 1.12: Sider asks set_match_settings only until the first module answers. When one above us did (and perhaps cleared the
-- first leg, as two_legs does for a pair it does not know), our rules go straight into the match info: +0x2c extra time,
-- +0x2f penalties, +0x31/+0x32 substitutions. after_set_conditions comes to every module, after set_match_settings.
local function regeln_nachsetzen(ctx)
  if gefragt then gefragt = false return end
  local o = m.set_match_settings(ctx, {})
  gefragt = false
  local a = o and mis_adresse(ctx)
  if not a then return end
  for ab, wert in pairs({ [0x2c] = o.extra_time, [0x2f] = o.penalties, [0x31] = o.substitutions, [0x32] = o.substitutions_in_extra_time }) do
    pcall(memory.write, a + ab, string.char(wert))
  end
  log("CalcioM-LivePatch: another module answered the match settings first, CalcioM's rules written after it")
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

-- 1.9 (Discord 19.12.): weather and time of day from CalcioM (flw\wetter.txt: wetter=sunny|cloudy|rainy|snowy,
-- tageszeit=tag|nacht; any other word leaves the game's choice). Before, only a weather.lua with CalcioM's addition read
-- the file, so with FL27's own one a night match could kick off in daylight. Our values go on top of the module's.
local WETTER = { sunny = { 0, 0 }, cloudy = { 1, 0 }, rainy = { 1, 2 }, snowy = { 2, 2 } }
local ZEIT = { tag = 0, nacht = 1 }
-- 1.11: line "fest=1" = Day or Night picked by hand in CalcioM: it also wins over the time of day a stadium's
-- force_weather.ini asks for. Without the line (time by the kick-off) the stadium's wish stays.
local WT = { gefragt = true, soll = nil, gemeldet = nil }
local function wetter_setzen(ctx, options)
  WT.soll = nil
  local f = io.open((ctx.sider_dir or "") .. "flw\\wetter.txt", "r")
  if not f then return nil end
  local t = f:read("*a") or ""
  f:close()
  local w, z = WETTER[t:match("wetter%s*=%s*(%a+)") or ""], ZEIT[t:match("tageszeit%s*=%s*(%a+)") or ""]
  if not w and not z then return nil end
  if w then options.weather, options.weather_effects = w[1], w[2] end
  if z then
    options.timeofday, WT.soll = z, z
    local fw = ctx.forced_weather
    if t:match("fest%s*=%s*1") and type(fw) == "table" and fw.Time_of_day then
      -- a copy without it, read by stadiums.lua right after us
      local neu = {}
      for k, v in pairs(fw) do if k ~= "Time_of_day" then neu[k] = v end end
      ctx.forced_weather = neu
      log("CalcioM-LivePatch: the stadium asks for " .. tostring(fw.Time_of_day) .. ", CalcioM's choice stays")
    end
  end
  log(string.format("CalcioM-LivePatch: weather %s, time of day %s (0 day, 1 night)", tostring(options.weather), tostring(options.timeofday)))
  return options
end
-- stadiums.lua asks ctx.weather_conditions (weather.lua); hooked when every module is loaded
local function wetter_einhaengen(ctx)
  local wc = ctx.weather_conditions
  if type(wc) ~= "table" or type(wc.set_conditions) ~= "function" or wc.calciom_wetter then return end
  local alt = wc.set_conditions
  wc.set_conditions = function(c, options, quelle)
    WT.gefragt = true
    local o = alt(c, options, quelle)
    return wetter_setzen(c, o or options) or o
  end
  wc.calciom_wetter = true
end
-- FL27 asks three or four times before a kick-off. 1.11: when nobody asked weather.lua in the round before (no
-- stadiums.lua, or another pack's that does not know it), we answer ourselves from then on.
function m.set_conditions(ctx, options)
  wetter_einhaengen(ctx)
  if ctx.weather_conditions and WT.gefragt then WT.gefragt = false return nil end
  return wetter_setzen(ctx, options)
end
-- what FL27 really has now, once per change: the line to look for when a match kicks off at the wrong time of day
function m.after_set_conditions(ctx)
  regeln_nachsetzen(ctx)
  local text = WT.soll and string.format("time of day wanted %d, FL27 has %s", WT.soll, tostring(ctx.timeofday))
  if text and text ~= WT.gemeldet then log("CalcioM-LivePatch: " .. text) end
  WT.gemeldet = text
end

local AUS = 65535
local function spielnummer(ctx)
  local a = WB.spiel and FFI and mis_adresse(ctx)
  if not a then return end
  local ok, e = pcall(function()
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
  local tid = tonumber(ctx.tournament_id)   -- may arrive as text
  if not WB.tid or (tid ~= AUS and tid ~= WB.tid) then return end
  if tid ~= WB.tid then
    log(string.format("CalcioM-LivePatch: exhibition shows competition %d", WB.tid))
    ctx.tournament_id = WB.tid
    WB.gesetzt = WB.tid
  end
  spielnummer(ctx)
end
function m.set_teams(ctx, home, away)
  wettbewerb_einhaengen(ctx)
  wetter_einhaengen(ctx)
  wettbewerb_lesen(ctx)
  -- a number we set ourselves in an earlier match counts as exhibition (in case Sider keeps it)
  if WB.gesetzt and tonumber(ctx.tournament_id) == WB.gesetzt then ctx.tournament_id = AUS end
  WB.gesetzt = nil
  if tonumber(ctx.tournament_id) == AUS then turnier_setzen(ctx) end
end
function m.make_key(ctx, filename)
  -- the side selection is left: the same moment the direct start loads the patches, before FL27 copies the plans into the match
  if filename and filename:find("ExhibiChangeCompeDesignKind.json", 1, true) then load_fluid() end
  if WB.tid and tonumber(ctx.tournament_id) == AUS then turnier_setzen(ctx) end
  return nil
end

-- 1.14 (Discord 29.12.: Champions League match with FL27's general scoreboard): FL27 picks the TV graphics' file name by
-- the competition id in its own match info, and an exhibition has none (-1), so it always asks for "...Pes.bin". A
-- scoreboard folder made for a licensed competition only has "...Ucl.bin", "...England.bin" and so on: ask for that one.
-- Not resultTeamRecord: inside, that file carries the competition's name too.
local LIZENZEN = { "Ucl", "England", "France", "Italy", "Spain", "Brazil", "Euro", "Acl" }
function m.rewrite(ctx, filename)
  if not WB.tid or not filename then return nil end
  local ordner, art, rest = string.match(filename, "^(common[\\/]menu[\\/]licence[\\/])(%w-)Pes(%w*%.bin)$")
  local sb = ctx.scoreboard_server and ctx.scoreboard_server.active_scoreboard
  if not sb or (art ~= "game2d" and art ~= "licenceTexture") then return nil end
  local function da(name)
    local f = io.open((ctx.sider_dir or "") .. "content\\scoreboards\\" .. sb .. "\\" .. name, "rb")
    if f then f:close() end
    return f ~= nil
  end
  if da(filename) then return nil end
  for _, l in ipairs(LIZENZEN) do
    local name = ordner .. art .. l .. rest
    if da(name) then return name end
  end
  return nil
end

-- 1.10: display_frame is registered only when CalcioM switched the half-time plan on (flw\halbzeitplan.txt "an=1", written
-- before every start of FL27); without the file it stays off. Read once here: a later change needs a restart of FL27.
local function halbzeitplan_an(ctx)
  local f = io.open((ctx.sider_dir or "") .. "flw\\halbzeitplan.txt", "r")
  if not f then return false end
  local t = f:read("*a") or ""
  f:close()
  return t:match("^an=(%d)") == "1"
end

function m.init(ctx)
  wettbewerb_einhaengen(ctx)
  ctx_ref = ctx
  ctx.pesm_livepatch_laden = load_all   -- the direct-start module calls it when the side selection is left (no F7 needed)
  DIR = ctx.sider_dir .. "content\\pesm-livepatch\\"
  ctx.register("set_match_settings", m.set_match_settings)
  ctx.register("set_conditions", m.set_conditions)
  ctx.register("after_set_conditions", m.after_set_conditions)
  ctx.register("set_teams", m.set_teams)
  ctx.register("livecpk_make_key", m.make_key)
  ctx.register("livecpk_rewrite", m.rewrite)
  ctx.register("key_down", m.key_down)
  ctx.register("overlay_on", m.overlay_on)
  local hz = halbzeitplan_an(ctx)
  if hz then ctx.register("display_frame", halbzeit_frame) end
  log("CalcioM-LivePatch: half-time plan " .. (hz and "on" or "off"))
  for _, n in ipairs({ "players.txt", "teams.txt", "halbzeit.txt" }) do   -- the game has just loaded the files as they are: older patches are in them already
    local f = io.open(DIR .. n, "w")
    if f then f:close() end
  end
  log(string.format("CalcioM-LivePatch %s: ready (F7 in the overlay), ffi %s", m.version, RPM and "ok" or "MISSING"))
end

return m
