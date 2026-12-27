local altTabRuntimeDir = os.getenv("XDG_RUNTIME_DIR")
if not altTabRuntimeDir or altTabRuntimeDir == "" then
    altTabRuntimeDir = "/tmp"
end
local ALT_TAB_STATE_PATH = altTabRuntimeDir .. "/hypr-alt-tab.state"

local altTab = {
    active = false,
    windows = {},
    selected = 0,
}

-- twitter was crashing my shit
local function escapeAltTabField(value)
    value = value or ""
    return (
        value
            :gsub("\\", "\\\\")
            :gsub("\n", "\\n")
            :gsub("\r", "\\r")
            :gsub("\t", "\\t")
    )
end

local function writeAltTabState()
    local lines = {
        "open " .. (altTab.active and "1" or "0"),
        "selected " .. tostring(altTab.selected),
        "count " .. tostring(#altTab.windows),
    }
    if altTab.active then
        for _, entry in ipairs(altTab.windows) do
            lines[#lines + 1] = "t:" .. escapeAltTabField(entry.title)
            lines[#lines + 1] = "c:" .. escapeAltTabField(entry.class)
        end
    end

    local tmpPath = ALT_TAB_STATE_PATH .. ".tmp"
    local file = io.open(tmpPath, "w")
    if not file then
        return
    end
    file:write(table.concat(lines, "\n") .. "\n")
    file:close()
    os.rename(tmpPath, ALT_TAB_STATE_PATH)
end

local function getAltTabWindows()
    local windows = {}
    for _, win in ipairs(hl.get_windows()) do
        if win.mapped and not win.hidden then
            local history = win.focus_history_id
            if not history or history < 0 then
                history = math.huge
            end
            windows[#windows + 1] = {
                address = win.address,
                title = win.title or "",
                class = win.class or "",
                history = history,
            }
        end
    end
    table.sort(windows, function(a, b)
        if a.history ~= b.history then
            return a.history < b.history
        end
        return a.address < b.address
    end)
    return windows
end

local function closeAltTab()
    altTab.active = false
    altTab.windows = {}
    altTab.selected = 0
    writeAltTabState()
end

local function cycleAltTab(forward)
    local step = forward and 1 or -1

    if not altTab.active then
        local windows = getAltTabWindows()
        if #windows <= 1 then
            return
        end

        local selected = forward and 1 or #windows
        local activeWindow = hl.get_active_window()
        for i, entry in ipairs(windows) do
            if activeWindow and entry.address == activeWindow.address then
                selected = (i - 1 + step) % #windows + 1
                break
            end
        end

        altTab.windows = windows
        altTab.selected = selected
        altTab.active = true
    else
        local count = #altTab.windows
        if count <= 1 then
            closeAltTab()
            return
        end
        altTab.selected = (altTab.selected - 1 + step) % count + 1
    end

    writeAltTabState()
end


local function commitAltTab()
    if not altTab.active then
        return
    end

    local selected = altTab.windows[altTab.selected]
    closeAltTab()

    if not selected then
        return
    end

    local target = hl.get_window("address:" .. selected.address)
    if target then
        hl.dispatch(hl.dsp.focus({ window = target }))
    end
end

local function startAltTabOverlay()
    hl.exec_cmd("pkill -f '[a]lt_tab[.]lua'; exec hyprtoolkit-lua /home/verti/.config/hypr/gui/alt_tab_gui.lua")
end

hl.on("input.keyboard.key", function(keycode, _, state)
    if not altTab.active then
        return
    end
    -- check for 64 and 108 if using alt idk
    if state == 0 and (keycode == 133 or keycode == 134) then
        commitAltTab()
    end
end)

hl.on("hyprland.shutdown", function()
    closeAltTab()
end)

hl.on("config.unload", function()
    closeAltTab()
end)

hl.on("config.reloaded", function()
    startAltTabOverlay()
end)

closeAltTab()

return {
    cycle = cycleAltTab,
    startOverlay = startAltTabOverlay
}
