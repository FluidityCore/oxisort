-- Oxi Agent Bridge by BMarin2003, contributed to Oxisort (GPL-3.0).
-- Oxisort loads this file instead of OxiAgentBridge.lua when it tests a mod
-- list inside a game. The first start makes a new game and plays it for a few
-- seconds; the next ones, in the same folder, continue that save. Each leaves
-- notes for Oxisort and closes the game, which saves it.
-- Oxisort may ask for longer rounds: then the player sleeps halfway through
-- each one and is kept fed and healed.
-- With OxiAgentBridgeBench.lua next to it, the new game is measured instead.
local SAVE = "OxisortTest"
local SECONDS = 20
-- Oxisort writes the minutes each round plays here when it asks for longer ones.
local MINUTES = "oxi_agent_bridge_minutes.txt"
local SLEEP_HOURS = 8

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

local function play()
    local ticks = 0
    local played = 0
    local second = getTimestamp()
    local slept = false
    -- OnTick stops while the game is paused, so only time that went by counts.
    Events.OnTick.Add(function()
        ticks = ticks + 1
        if played >= seconds or getTimestamp() == second then return end
        second = getTimestamp()
        played = played + 1
        if long and not slept and played >= seconds / 2 then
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
