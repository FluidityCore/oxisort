-- Oxi Agent Bridge by BMarin2003, contributed to Oxisort (GPL-3.0).
-- Oxisort adds this file next to OxiAgentBridgeWorld.lua when it measures a mod
-- list: the new game goes through the same phases every time, at the same place
-- and hour, and notes how long each frame took. Besides the zombies a phase
-- brings there are only the few the map itself places.
OxiAgentBridgeBench = {}

-- Milliseconds of each phase: the first ones let the game settle and don't count.
local SETTLE, MEASURE = 8000, 15000
-- A street of Muldraugh, and how fast the travel leaves it, in tiles per millisecond.
local X, Y, SPEED = 10650, 9990, 0.012

function OxiAgentBridgeBench.prepare()
    -- Not "Zombies" = None: the game then refuses to add any.
    getSandboxOptions():set("ZombieConfig.PopulationMultiplier", 0.0)
    getSandboxOptions():set("ZombieLore.ZombiesDragDown", false)
    getSandboxOptions():toLua()
end

-- Rings of ten zombies close to the player: farther squares may not be loaded.
local function horde(count)
    for i = 0, count / 10 - 1 do
        local angle, distance = i * 2.4, 12 + (i % 4) * 3
        local x, y = X + math.cos(angle) * distance, Y + math.sin(angle) * distance
        addZombiesInOutfit(math.floor(x), math.floor(y), 0, 10, nil, 50)
    end
end

local function moveTo(player, x, y)
    player:setX(x)
    player:setY(y)
    player:setLastX(x)
    player:setLastY(y)
end

-- `setup` runs once and `step` every frame, with the phase's milliseconds so far.
local PHASES = {
    { name = "idle", setup = function(player) player:teleportTo(X, Y, 0) end },
    { name = "horde_100", setup = function() horde(100) end },
    { name = "horde_300", setup = function() horde(200) end },
    { name = "travel", step = function(player, elapsed) moveTo(player, X, Y - elapsed * SPEED) end },
}

local function liftTheFrameCap()
    getPerformance():setFramerate(1000)
    getPerformance():setFramerateUncapped(true)
    getCore():setOptionVSync(false)
end

-- In first person Project Viewpoint runs the game at 30 ticks a second and draws
-- frames of its own between them, which Lua can't count: those are ticks.
local function countsTicks()
    local view = Viewpoint and Viewpoint.View
    return view ~= nil and view.next() ~= "first"
end

local function line(phase, frames)
    local groups = {}
    for ms, count in pairs(frames) do table.insert(groups, ms .. ":" .. count) end
    local unit = countsTicks() and " ticks" or ""
    return phase.name .. " " .. getCell():getZombieList():size() .. " " .. table.concat(groups, ",") .. unit
end

function OxiAgentBridgeBench.measure(finish)
    local player = getPlayer()
    liftTheFrameCap()
    local index, began, last, frames = 0, 0, 0, {}
    local lines = {}
    local function nextPhase(now)
        index, began, last, frames = index + 1, now, now, {}
        if not PHASES[index] then return end
        getGameTime():setTimeOfDay(13)
        getClimateManager():stopWeatherAndThunder()
        if PHASES[index].setup then PHASES[index].setup(player) end
    end
    nextPhase(getTimestampMs())
    -- OnTick runs once per frame; OnPreUIDraw only as often as the interface is drawn.
    Events.OnTick.Add(function()
        local phase = PHASES[index]
        if not phase then return end
        -- A dead player's world runs far faster: the phases left would say nothing.
        if player:isDead() then
            index = #PHASES + 1
            finish(table.concat(lines, "\n"))
            return
        end
        -- The god mode only works with -debug.
        player:getBodyDamage():RestoreToFullHealth()
        local now = getTimestampMs()
        if phase.step then phase.step(player, now - began) end
        if now - began > SETTLE then frames[now - last] = (frames[now - last] or 0) + 1 end
        last = now
        if now - began <= SETTLE + MEASURE then return end
        table.insert(lines, line(phase, frames))
        nextPhase(now)
        if not PHASES[index] then finish(table.concat(lines, "\n")) end
    end)
end
