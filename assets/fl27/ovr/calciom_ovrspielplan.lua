-- calciom_ovrspielplan.lua (CalcioM): FL27's game plan shows CalcioM's own rating of a player on each position.
-- CalcioM writes flw\ovr.txt before a match (src/ovrspielplan.rs); without a valid file FL27 shows its own numbers.
-- Hooked is only the small function of the game plan (0x1408e1c60: pitch, bench, details, role choice), in the running
-- game's memory. Abilities, database and exe stay as they are. F11 in the overlay switches it on and off.

local m = { version = "1.0" }

local MAX = 200                     -- players in the table (src/ovrspielplan.rs has the same limit)
local F11 = 0x7A

local FUNCTION = 0x1408e1c60        -- FL_2027.exe 1.00
local PLACE = FUNCTION + 0x18       -- from here on rcx holds the player record
local RATING = 0x1415130f0          -- the game's own rating: rcx = record, rdx = pointer to the position, r8d = condition
local ORIGINAL = "\x89\x54\x24\x10\x48\x83\xec\x28\x48\x8b\x49\x08\x48\x85\xc9\x75\x07\x32\xc0\x48\x83\xc4\x28\xc3"
    .. "\x41\xb8\x02\x00\x00\x00\x48\x8d\x54\x24\x38\xe8\x68\x14\xc3\x00\x48\x83\xc4\x28\xc3"
local JUMP = "\xff\x25\x00\x00\x00\x00"     -- jmp [rip], followed by the target (8 bytes)

-- layout of the cave: code, counters, table. An entry: u32 id, u8 main position, 13 x u8 value, 2 bytes free; id 0 ends it
local CALLS, HITS, ACTIVE, TABLE, ENTRY = 0xa0, 0xa4, 0xa8, 0xb0, 20
local SIZE = TABLE + (MAX + 1) * ENTRY

local cave                          -- its address once hooked
local info = "not active"
local file, last                    -- path of ovr.txt, its text as last taken over
local count, reason = 0, "no file"

local function u32(n) return memory.pack("u32", n) end

local function machine_code()
    local c = ""
    local function add(s) c = c .. s end
    -- an instruction with a rip-relative address; rest = its bytes after the distance
    local function rel(op, target, rest) rest = rest or ""; add(op .. memory.pack("i32", target - (#c + #op + 4 + #rest)) .. rest) end
    add("\x48\x89\x4c\x24\x20")                     -- mov [rsp+20h],rcx     keep the record (free space of the frame)
    add("\x41\xb8\x02\x00\x00\x00")                 -- mov r8d,2             as in the original
    add("\x48\x8d\x54\x24\x38")                     -- lea rdx,[rsp+38h]     as in the original
    add("\x48\xb8" .. memory.pack("u64", RATING))   -- mov rax,RATING
    add("\xff\xd0")                                 -- call rax
    add("\x51\x52\x41\x50")                         -- push rcx; push rdx; push r8
    add("\x48\x8b\x4c\x24\x38")                     -- mov rcx,[rsp+38h]     the record
    rel("\xff\x05", CALLS)                          -- inc dword [CALLS]
    rel("\x83\x3d", ACTIVE, "\x00")                 -- cmp dword [ACTIVE],0
    add("\x74\x3b")                                 -- je done
    add("\x8b\x49\x30")                             -- mov ecx,[rcx+30h]     player id
    rel("\x48\x8d\x15", TABLE)                      -- lea rdx,[TABLE]
    add("\x44\x8b\x02")                             -- next: mov r8d,[rdx]
    add("\x45\x85\xc0")                             -- test r8d,r8d
    add("\x74\x29")                                 -- je done               end of the table
    add("\x44\x3b\xc1")                             -- cmp r8d,ecx
    add("\x74\x06")                                 -- je hit
    add("\x48\x83\xc2\x14")                         -- add rdx,20
    add("\xeb\xed")                                 -- jmp next
    add("\x44\x8b\x44\x24\x50")                     -- hit: mov r8d,[rsp+50h]     the position asked for
    add("\x41\x83\xf8\x0d")                         -- cmp r8d,13
    add("\x72\x07")                                 -- jb value
    add("\x77\x11")                                 -- ja done               no such position
    add("\x44\x0f\xb6\x42\x04")                     -- movzx r8d,byte [rdx+4]     13 = his main position
    add("\x42\x0f\xb6\x44\x02\x05")                 -- value: movzx eax,byte [rdx+r8+5]
    rel("\xff\x05", HITS)                           -- inc dword [HITS]
    add("\x41\x58\x5a\x59")                         -- done: pop r8; pop rdx; pop rcx
    add("\x48\x83\xc4\x28\xc3")                     -- add rsp,28h; ret      as in the original
    return c
end

-- the text of ovr.txt -> table bytes and number of players; nil and the reason when anything in it is off
local function parse(text)
    if not text then return nil, "no file" end
    local n = tonumber(text:match("^CALCIOM%-OVR 1 (%d+)\r?\n"))
    if not n or n > MAX then return nil, "bad header" end
    local out, seen, k, first = {}, {}, 0, true
    for line in text:gmatch("([^\r\n]+)\r?\n") do
        if first then first = false else
            local v = {}
            for w in line:gmatch("%S+") do
                if not w:match("^%d+$") or #w > 10 then return nil, "bad line " .. (k + 1) end
                v[#v + 1] = tonumber(w)
            end
            if #v ~= 15 or v[1] < 1 or v[1] > 0xffffffff or seen[v[1]] or v[2] > 12 then return nil, "bad line " .. (k + 1) end
            for i = 3, 15 do if v[i] < 1 or v[i] > 99 then return nil, "bad value in line " .. (k + 1) end end
            seen[v[1]], k = true, k + 1
            out[k] = u32(v[1]) .. string.char(unpack(v, 2, 15)) .. "\0\0"
        end
    end
    if k ~= n then return nil, "incomplete" end
    return table.concat(out), n
end

local function number(at) return memory.unpack("u32", memory.read(cave + at, 4)) end

-- takes over ovr.txt when it changed; a missing or bad file empties the table (FL27's own numbers)
local function load_file()
    if not cave then return end
    local f, text = io.open(file, "rb"), nil
    if f then text = f:read(65536); f:close() end
    if text == last and count >= 0 then return end
    last = text
    local bytes, n = parse(text)
    count, reason = bytes and n or 0, not bytes and n or nil
    local on = number(ACTIVE)
    memory.write(cave + ACTIVE, u32(0))
    memory.write(cave + TABLE, (bytes or "") .. ("\0"):rep((MAX + 1 - count) * ENTRY))
    memory.write(cave + ACTIVE, u32(on))
    log("[calciom_ovrspielplan] " .. count .. " players" .. (reason and " (" .. reason .. ")" or ""))
end

local function hook()
    local code = machine_code()
    local now = memory.read(FUNCTION, #ORIGINAL)
    local head = PLACE - FUNCTION
    if now == ORIGINAL then
        -- as u64, so that it can be calculated with
        local new = memory.unpack("u64", memory.pack("u64", memory.allocate_codecave(SIZE)))
        memory.write(new, code)
        memory.write(new + CALLS, u32(0) .. u32(0) .. u32(1))
        memory.write(new + TABLE, ("\0"):rep((MAX + 1) * ENTRY))
        if memory.read(new, #code) ~= code then error("code cave not readable") end
        memory.write(PLACE, JUMP .. memory.pack("u64", new))
        cave = new
    elseif now:sub(1, head + #JUMP) == ORIGINAL:sub(1, head) .. JUMP then
        -- redirected already: go on only with our own cave (Sider loaded its modules again)
        local target = memory.unpack("u64", now:sub(head + #JUMP + 1, head + #JUMP + 8))
        if memory.read(target, #code) ~= code then info = "not active: another module uses this place"; return end
        cave = target
    else
        info = "not active: unknown exe, nothing changed"
        return
    end
    info = "active, cave " .. memory.hex(cave)
end

-- FL27 stays open between matches: every step of its exhibition menu looks for a new file
local function flow_step(ctx, filename)
    if filename and filename:find("flow[\\/]Exhibition[\\/]") then load_file() end
end

local function key_down(ctx, vkey)
    if vkey ~= F11 or not cave then return end
    memory.write(cave + ACTIVE, u32(1 - number(ACTIVE)))
    log("[calciom_ovrspielplan] " .. (number(ACTIVE) == 1 and "ON" or "OFF"))
end

local function overlay_on(ctx)
    local s = "CalcioM ratings in the game plan " .. m.version .. "\n" .. info
    if not cave then return s end
    return s .. string.format("\n%s (F11 = on/off)\nplayers: %d%s\nasked: %d, replaced: %d", number(ACTIVE) == 1 and "ON" or "OFF",
        count, reason and " (" .. reason .. ")" or "", number(CALLS), number(HITS))
end

function m.init(ctx)
    file = (ctx.sider_dir or "") .. "flw\\ovr.txt"
    hook()      -- an error in here: Sider switches the module off and writes the reason to sider.log (its Lua has no pcall)
    log("[calciom_ovrspielplan] " .. info)
    count = -1  -- nothing taken over yet
    load_file()
    ctx.register("livecpk_make_key", flow_step)
    ctx.register("key_down", key_down)
    ctx.register("overlay_on", overlay_on)
end

return m
