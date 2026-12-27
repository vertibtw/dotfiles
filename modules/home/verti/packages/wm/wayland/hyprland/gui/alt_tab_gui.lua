-- the gui part
local ht = assert(hyprtoolkit, "hyprtoolkit global is missing")

local backend, backendError = ht.Backend.create()
assert(backend, backendError)

local function runtimeDir()
    local dir = os.getenv("XDG_RUNTIME_DIR")
    if not dir or dir == "" then
        return "/tmp"
    end
    return dir
end

local STATE_PATH = runtimeDir() .. "/hypr-alt-tab.state"
local POLL_MS = 25

local WIDTH = 520
local MAX_VISIBLE = 12
local ROW_HEIGHT = 36
local ROW_GAP = 4
local PADDING = 12
local TOP_MARGIN = 80

-- I hate this.
local COLOR_WINDOW_BG = ht.color(0xF21E1E2E)
local COLOR_WINDOW_BORDER = ht.color(0xFF45475A)
local COLOR_ROW_BG = ht.color(0xFF313244)
local COLOR_ROW_SELECTED = ht.color(0xFF89B4FA) -- keeping this as a separate variable in case I want to customize it later idk
local COLOR_TEXT = ht.color(0xFFCDD6F4)
local COLOR_TEXT_SELECTED = ht.color(0xFF11111B)

local window = assert(ht.WindowBuilder.begin()
    :type(ht.HT_WINDOW_LAYER)
    :app_title("Alt Tab")
    :app_class("alt-tab")
    :preferred_size(ht.vec2(WIDTH, PADDING * 2 + ROW_HEIGHT))
    :margin_top_left(ht.vec2(0, TOP_MARGIN))
    :layer(3)
    :anchor(1)
    :exclusive_zone(0)
    :kb_interactive(0)
    :resizable(false)
    :commence())

local background = assert(ht.RectangleBuilder.begin()
    :color(COLOR_WINDOW_BG)
    :border_color(COLOR_WINDOW_BORDER)
    :border_thickness(1)
    :rounding(0)
    :size(ht.dynamic_size(ht.HT_SIZE_PERCENT, ht.HT_SIZE_PERCENT, 1, 1))
    :commence())

local list = assert(ht.ColumnLayoutBuilder.begin()
    :gap(ROW_GAP)
    :size(ht.dynamic_size(ht.HT_SIZE_PERCENT, ht.HT_SIZE_PERCENT, 1, 1))
    :commence())
list:set_margin(PADDING)

background:add_child(list)
window:root():add_child(background)

local isOpen = false
local currentHeight = nil
local lastContent = nil

-- twitter was crashing ts sometimes and I had no idea why lol
local function unescape(value)
    return (value:gsub("\\(.)", function(char)
        if char == "n" then
            return "\n"
        elseif char == "r" then
            return "\r"
        elseif char == "t" then
            return "\t"
        elseif char == "\\" then
            return "\\"
        end
        return char
    end))
end

local function parseState(content)
    local lines = {}
    for line in content:gmatch("[^\n]+") do
        lines[#lines + 1] = line
    end

    local state = { open = false, selected = 0, windows = {} }
    if lines[1] == "open 1" then
        state.open = true
    end
    if lines[2] and lines[2]:sub(1, 9) == "selected " then
        state.selected = tonumber(lines[2]:sub(10)) or 0
    end

    local count = 0
    if lines[3] and lines[3]:sub(1, 6) == "count " then
        count = tonumber(lines[3]:sub(7)) or 0
    end

    local index = 4
    for _ = 1, count do
        local titleLine = lines[index]
        local classLine = lines[index + 1]
        if not titleLine or not classLine then
            break
        end

        local title = titleLine:sub(1, 2) == "t:" and unescape(titleLine:sub(3)) or ""
        local class = classLine:sub(1, 2) == "c:" and unescape(classLine:sub(3)) or ""
        state.windows[#state.windows + 1] = { title = title, class = class }
        index = index + 2
    end

    return state
end

local function renderState(state)
    local windows = state.windows
    if not state.open or #windows == 0 then
        if isOpen then
            window:close()
            isOpen = false
        end
        currentHeight = nil
        return
    end

    local selected = math.max(1, math.min(#windows, state.selected or 1))

    local first, last
    if #windows <= MAX_VISIBLE then
        first, last = 1, #windows
    else
        first = selected - math.floor(MAX_VISIBLE / 2)
        first = math.max(1, math.min(first, #windows - MAX_VISIBLE + 1))
        last = first + MAX_VISIBLE - 1
    end

    if not isOpen then
        window:open()
        isOpen = true
        currentHeight = nil
    end

    list:clear_children()

    for i = first, last do
        local entry = windows[i]
        local isSelected = i == selected
        local label = entry.title
        if not label or label == "" then
            label = entry.class
        end
        if not label or label == "" then
            label = "(unnamed)"
        end

        local row = assert(ht.RectangleBuilder.begin()
            :color(isSelected and COLOR_ROW_SELECTED or COLOR_ROW_BG)
            :rounding(0)
            :size(ht.dynamic_size(ht.HT_SIZE_PERCENT, ht.HT_SIZE_ABSOLUTE, 1, ROW_HEIGHT))
            :commence())

        local text = assert(ht.TextBuilder.begin()
            :text(label)
            :color(isSelected and COLOR_TEXT_SELECTED or COLOR_TEXT)
            :font_size(ht.font_size(ht.HT_FONT_ABSOLUTE, 14))
            :size(ht.dynamic_size(ht.HT_SIZE_PERCENT, ht.HT_SIZE_AUTO, 1, 1))
            :commence())
        text:set_margin(8)

        row:add_child(text)
        list:add_child(row)
    end

    local visible = last - first + 1
    local height = PADDING * 2 + visible * ROW_HEIGHT + (visible - 1) * ROW_GAP
    if height ~= currentHeight then
        window:set_size(ht.vec2(WIDTH, height))
        currentHeight = height
    end

    list:force_reposition()
end

local function readStateFile()
    local file = io.open(STATE_PATH, "r")
    if not file then
        return nil
    end
    local content = file:read("*a")
    file:close()
    return content
end

local windowClosedConnection = window:on_layer_closed(function()
    isOpen = false
    currentHeight = nil
    lastContent = nil
end)

local poll
function poll()
    local ok, err = pcall(function()
        local content = readStateFile()
        if content ~= lastContent then
            lastContent = content
            if content == nil then
                renderState({ open = false, selected = 0, windows = {} })
            else
                renderState(parseState(content))
            end
        end
    end)
    if not ok then
        io.stderr:write("alt_tab overlay error: " .. tostring(err) .. "\n")
    end
    backend:add_timer(POLL_MS, poll)
end

poll()
backend:enter_loop()
