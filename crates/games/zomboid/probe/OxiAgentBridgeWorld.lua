-- Oxi Agent Bridge by BMarin2003, contributed to Oxisort (GPL-3.0).
-- Oxisort loads this file instead of OxiAgentBridge.lua when it tests a mod
-- list inside a game. The first start makes a new game and plays it for a few
-- seconds; the next ones, in the same folder, continue that save. Each leaves
-- notes for Oxisort and closes the game, which saves it.
-- Oxisort may ask for longer rounds: then the player sleeps halfway through
-- each one and is kept fed and healed. In debug mode it may ask to stress the
-- game instead of sleeping.
-- With OxiAgentBridgeBench.lua next to it, the new game is measured instead.
local SAVE = "OxisortTest"
local SECONDS = 20
-- Oxisort writes the minutes each round plays here when it asks for longer ones.
local MINUTES = "oxi_agent_bridge_minutes.txt"
local SLEEP_HOURS = 8
-- Oxisort writes this file when it asks to stress the game, only in debug mode.
local STRESS = "oxi_agent_bridge_stress.txt"
local PHASE_SECONDS = 60
-- Tiles a second the travel phase goes north, as list bench does.
local TRAVEL_SPEED = 12

-- The first line of a file the mod can read, or nil when there is none.
local function firstLine(file)
    local reader = getFileReader(file, false)
    if not reader then return nil end
    local line = reader:readLine()
    reader:close()
    return line or ""
end

local function finished(name)
    return firstLine("oxi_agent_bridge_" .. name .. "_ready.txt") ~= nil
end

-- Each start's last note says there is a save to continue: "new" is followed
-- by "continue", then "continue2", "continue3"…
local round = "new"
if finished(round) then
    round = "continue"
    local number = 2
    while finished(round) do
        round = "continue" .. number
        number = number + 1
    end
end

local minutes = tonumber(firstLine(MINUTES) or "")
local seconds = minutes and minutes * 60 or SECONDS
-- Only a round over a minute sleeps and keeps the player alive.
local long = minutes ~= nil and minutes > 1
local stress = long and firstLine(STRESS) ~= nil

local function note(moment, text)
    local writer = getFileWriter("oxi_agent_bridge_" .. round .. "_" .. moment .. ".txt", true, false)
    writer:write(text .. "\n")
    writer:close()
end

local function newGame()
    -- Without it the save's mods.txt is empty, and continuing it reloads Lua without any mod.
    ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
    MainScreen.instance:setDefaultSandboxVars()
    if OxiAgentBridgeBench then OxiAgentBridgeBench.prepare() end
    -- Healing doesn't save a player being dragged down: it kills at once. A
    -- dead player's save can't be continued, so the next round would wait in
    -- character creation.
    if long then
        getSandboxOptions():set("ZombieLore.ZombiesDragDown", false)
        getSandboxOptions():toLua()
    end
    getWorld():setGameMode(GameMode.SANDBOX)
    getWorld():setMap("DEFAULT")
    MapSpawnSelect.instance:useDefaultSpawnRegion()
    getWorld():setWorld(SAVE)
    createWorld(SAVE)
    GameWindow.doRenderEvent(false)
    forceChangeState(LoadingQueueState.new())
end

-- From here on Oxisort clicks the window: once loaded, the game waits for it.
local function enterGame()
    -- In debug mode the game turns this on after OnGameBoot: a mod's Lua error
    -- would then stop it in the Lua debugger, and nobody is there to close it.
    if isDebugEnabled() then UIManager.setShowLuaDebuggerOnError(false) end
    note("asked", SAVE)
    if round == "new" then
        newGame()
    else
        MainScreen.continueLatestSave("Sandbox", SAVE)
    end
end

local function quit(text)
    note("ready", text)
    getCore():quitToDesktop()
end

-- With the calls of the game's own menu (ISWorldObjectContextMenu, 42.23.0):
-- the fastest speed runs through the hours asleep, and their events with them,
-- and the game saves as the player falls asleep.
local function sleep(player)
    local wake = getGameTime():getTimeOfDay() + SLEEP_HOURS
    if wake >= 24 then wake = wake - 24 end
    player:setForceWakeUpTime(wake)
    player:setAsleepTime(0.0)
    player:setAsleep(true)
    getSleepingEvent():setPlayerFallAsleep(player, SLEEP_HOURS)
    if IsoPlayer.allPlayersAsleep() then
        UIManager.getSpeedControls():SetCurrentGameSpeed(3)
        save(true)
    end
end

-- Rings of ten zombies close to the player: farther squares may not be loaded.
local function hordeAround(player, count)
    for i = 0, count / 10 - 1 do
        local angle, distance = i * 2.4, 12 + (i % 4) * 3
        local x = player:getX() + math.cos(angle) * distance
        local y = player:getY() + math.sin(angle) * distance
        addZombiesInOutfit(math.floor(x), math.floor(y), 0, 10, nil, 50)
    end
end

local function vehiclesAround(player)
    local x, y = math.floor(player:getX()), math.floor(player:getY())
    for i = -2, 2 do
        local square = getCell():getGridSquare(x + i * 4, y + 6, 0)
        if square then addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, square) end
    end
end

local function moveTo(player, x, y)
    player:setX(x)
    player:setY(y)
    player:setLastX(x)
    player:setLastY(y)
end

local travel = {}

-- With the calls of the game's debug menu (ISSpawnHordeUI, WeatherFXDebug,
-- ISSpawnVehicleUI; 42.23.0). `step` runs every tick until the next phase.
local PHASES = {
    { name = "horde", start = function(player) hordeAround(player, 200) end },
    { name = "storm", start = function() getClimateManager():triggerCustomWeatherStage(3, 48) end },
    { name = "blizzard", start = function() getClimateManager():triggerCustomWeatherStage(7, 48) end },
    { name = "night", start = function() getGameTime():setTimeOfDay(23) end },
    { name = "vehicles", start = vehiclesAround },
    {
        name = "travel",
        start = function(player) travel = { x = player:getX(), y = player:getY(), began = getTimestampMs() } end,
        step = function(player)
            moveTo(player, travel.x, travel.y - (getTimestampMs() - travel.began) * TRAVEL_SPEED / 1000)
        end,
    },
}

-- Each minute starts the next phase, in turn, and says so in the log with the
-- zombies loaded, to place a mod's errors in time. A phase that fails says why.
local function startPhase(played)
    if (played - 1) % PHASE_SECONDS ~= 0 then return nil end
    local phase = PHASES[math.floor((played - 1) / PHASE_SECONDS) % #PHASES + 1]
    local done, why = pcall(phase.start, getPlayer())
    local zombies = getCell():getZombieList():size()
    print("[OxiAgentBridge] Stress: " .. phase.name .. ", " .. zombies .. " zombies"
        .. (done and "" or " (failed: " .. tostring(why) .. ")"))
    return phase
end

local function play()
    local ticks = 0
    local played = 0
    local second = getTimestamp()
    local slept = false
    local phase
    -- OnTick stops while the game is paused, so only time that went by counts.
    Events.OnTick.Add(function()
        ticks = ticks + 1
        if phase and phase.step and played < seconds then phase.step(getPlayer()) end
        if played >= seconds or getTimestamp() == second then return end
        second = getTimestamp()
        played = played + 1
        if stress then phase = startPhase(played) or phase end
        if long and not stress and not slept and played >= seconds / 2 then
            slept = true
            sleep(getPlayer())
        end
        if played < seconds then return end
        local player = getPlayer()
        local where = player and math.floor(player:getX()) .. "," .. math.floor(player:getY()) or "nowhere"
        quit(ticks .. " ticks, player at " .. where)
    end)
end

-- A death would end the test without saying anything of the mods. The log
-- says when the player falls asleep, wakes up or dies.
-- ponytail: a death is only logged; the next round still times out in
-- character creation. Report it in the JSON if deaths happen without drag-downs.
local function keepAlive()
    local asleep = false
    Events.OnPlayerDeath.Add(function()
        print("[OxiAgentBridge] Died at hour " .. math.floor(getGameTime():getTimeOfDay()))
    end)
    Events.OnTick.Add(function()
        local player = getPlayer()
        if not player then return end
        player:getStats():set(CharacterStat.HUNGER, 0)
        player:getStats():set(CharacterStat.THIRST, 0)
        -- The god mode only works with -debug.
        player:getBodyDamage():RestoreToFullHealth()
        if player:isAsleep() == asleep then return end
        asleep = player:isAsleep()
        local hour = math.floor(getGameTime():getTimeOfDay())
        print("[OxiAgentBridge] " .. (asleep and "Asleep" or "Awake") .. " at hour " .. hour)
    end)
end

-- Project Viewpoint starts in the game's isometric view, where most of what it
-- and its add-ons do never runs. `next` names the view `cycle` would go to:
-- "first" only from the isometric one.
local function playInFirstPerson()
    local view = Viewpoint and Viewpoint.View
    if not view then return end
    local tried = 0
    Events.OnTick.Add(function()
        if getTimestamp() == tried or view.next() ~= "first" then return end
        tried = getTimestamp()
        view.cycle()
        print("[OxiAgentBridge] Viewpoint's view: next is now " .. tostring(view.next()))
    end)
end

local function enterWorld()
    note("entered", SAVE)
    -- God mode only works in debug mode; it stops a drag-down too. Zombies
    -- still come and attack, unlike in ghost mode.
    if isDebugEnabled() then getPlayer():setGodMod(true) end
    playInFirstPerson()
    if OxiAgentBridgeBench then
        OxiAgentBridgeBench.measure(quit)
    else
        if long then keepAlive() end
        play()
    end
    -- A mod's first-run window may pause the game, and nobody is there to close it.
    Events.OnTickEvenPaused.Add(function()
        if isGamePaused() then setGameSpeed(1) end
    end)
end

Events.OnMainMenuEnter.Add(enterGame)
Events.OnGameStart.Add(enterWorld)
