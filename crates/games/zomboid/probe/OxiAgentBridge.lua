-- Oxi Agent Bridge by BMarin2003, contributed to Oxisort (GPL-3.0).
-- Oxisort loads it last when it tests a mod list. At the main menu every mod's
-- client and shared Lua has loaded, so it leaves a note for Oxisort and closes
-- the game.
local function listLoaded()
    local writer = getFileWriter("oxi_agent_bridge_ready.txt", true, false)
    writer:write("loaded\n")
    writer:close()
    getCore():quitToDesktop()
end

Events.OnMainMenuEnter.Add(listLoaded)
