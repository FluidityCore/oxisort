-- Oxi Agent Bridge by BMarin2003, contributed to Oxisort (GPL-3.0).
-- Oxisort loads this file instead of OxiAgentBridge.lua when it tests a mod
-- list inside a game. The first start makes a new game and plays it for a few
-- seconds; the second one, in the same folder, continues that save. Each leaves
-- notes for Oxisort and closes the game, which saves it.
-- With OxiAgentBridgeBench.lua next to it, the new game is measured instead.
local SAVE = "OxisortTest"
local SECONDS = 20

-- The first start's last note says whether there is a save to continue.
local round = "new"
local saved = getFileReader("oxi_agent_bridge_new_ready.txt", false)
if saved then
    saved:close()
    round = "continue"
end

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

local function play()
    local ticks = 0
    local played = 0
    local second = getTimestamp()
    -- OnTick stops while the game is paused, so only time that went by counts.
    Events.OnTick.Add(function()
        ticks = ticks + 1
        if played >= SECONDS or getTimestamp() == second then return end
        second = getTimestamp()
        played = played + 1
        if played < SECONDS then return end
        local player = getPlayer()
        local where = player and math.floor(player:getX()) .. "," .. math.floor(player:getY()) or "nowhere"
        quit(ticks .. " ticks, player at " .. where)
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
    playInFirstPerson()
    if OxiAgentBridgeBench then
        OxiAgentBridgeBench.measure(quit)
    else
        play()
    end
    -- A mod's first-run window may pause the game, and nobody is there to close it.
    Events.OnTickEvenPaused.Add(function()
        if isGamePaused() then setGameSpeed(1) end
    end)
end

Events.OnMainMenuEnter.Add(enterGame)
Events.OnGameStart.Add(enterWorld)
