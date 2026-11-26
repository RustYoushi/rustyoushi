-- API request format adapted from the Apache-2.0 Keiyoushi MangaFire source.
local util = require("common")
local base = "https://mangafire.to"
local stages = {
    { base64.decode("yINlmUNho8VYJT+ibTIP+9ESiULpVEtMOoD6U6lRE0R/xwXo/Xp9NrUgC4cw/Lmo33vUyjUE40kUoEWIr/fxfNNcq2s79ShQ5NhNrFnJ4hXPwOu/SuXzIbuTQKGFvfm08E9jvCfqAtoDqvQq3dVWPQFmJjgvkISBeXY3BgANR+yVnjGbcxZ47d6kLNfZPIayTq3/YGySb1KuVZodWp/WGNAO5pfMcpaK53Hhs0allBszaMaxuouOwdxbwgxIw6YunSsXjI05Yi0j9j4eHKfSXR8Ifo/Od+8iamRfCXTyvm7NGRGYdcQ0ywcK/u6RXhrbcCm4t2eCtrDgQVecJGkQ+A=="), base64.decode("0Ec58JOY3uBzJK9m3zqIOpdlF7UFiax9DmA="), 0x5a },
    { base64.decode("IUFltCxD3Oc2cwCgkJffthaOg9cgPUb0LgW6H/VtfcF0kc5F25t+aWj6JH9VOhOaY0rAFdUxlDnl5BLNvwEJvQtP5qcw7vdb/K+chnbwnspSHT8mz5lqwz41TezG0hkO06FTjJZhsyNuFLDpD2ZZxQj/QIRcF90zpmQ7Byu483WsQqUE0C342HL+JXngRB6fRzxRyVTaKu83h7UYTJ0QMt6ixFh6S3F8gqkKwrGTL3jHNBsD45UnifK8+RGtishQV2K3rujLKEkiZxpr2dYcudFW4oFsDKhad3CLBvuyTqsCo4B7mL5IKQ1vXo/MOOvq1I1d8ar9X6Ttu5KF4fZgiA=="), base64.decode("AAdjb1iPY8CiDmq9H34tKTBF8a3oDQ=="), 0x35 },
    { base64.decode("NQHlu1/wVO5EmkwQymF810qqY2xG1k2obcas4Z9mCsPEIFl9pRIjFxbJ7ybMHbBckT5Ton85E0FOeHezbh/mjlEYpmpnlXOS8dgrqeq2KfxImTh1YK9y0PeMNhzA1OQzSY9brYOJq/l2QnE/hwOeZIhPixVSKIUlDb5vLcH6RWKxkIEMuP0bDwIqQ71AJJaEaMJL7A6YtyIwoRT+L5v4aZzodN/0+3nOGsfblFjgxSfPzVDjNFeNl5P26+kEC/8AHgdrpAbt3hHz3HrRN1Y6e+JHgF7ncFWnoF0y3THL1S71WgWGCa6KtSzTCCG58n68nTyj2T3Sshk7utqCtMi/ZQ=="), base64.decode("DELOJgPsVaCcblDtTGMdHzM="), 0xba },
}

local function get(path, query)
    query = query or {}
    local keys = {}
    for key in pairs(query) do keys[#keys + 1] = key end
    table.sort(keys)
    local pairs_to_sign = {}
    for _, key in ipairs(keys) do
        local indexed = key:gsub("%[%]$", "[0]")
        pairs_to_sign[#pairs_to_sign + 1] = indexed .. "=" .. query[key]
    end
    local message = path
    if #keys > 0 then message = message .. "?" .. table.concat(pairs_to_sign, "&") end
    local bytes = { string.byte(message, 1, #message) }
    for _, stage in ipairs(stages) do
        local lookup, key, previous = stage[1], stage[2], stage[3]
        for i, byte in ipairs(bytes) do
            local index = bit32.bxor(byte, key:byte((i - 1) % #key + 1), previous)
            previous = lookup:byte(index + 1)
            bytes[i] = previous
        end
    end
    query.vrf = base64.encode(string.char(table.unpack(bytes))):gsub("%+", "-"):gsub("/", "_"):gsub("=+$", "")
    return json.decode(util.get(base .. "/api" .. path, { query = query, headers = { Accept = "application/json" } }))
end

return util.plugin({ id = "mangafire", name = "MangaFire", base = base }, {
    search = function(query)
        local data = get("/titles", { keyword = query:sub(1, 200), ["languages[]"] = "en", page = 1, limit = 50 })
        local results = {}
        for _, item in ipairs(data.items) do
            results[#results + 1] = { id = item.hid, title = item.title, url = base .. "/title/" .. item.hid }
        end
        return results
    end,
    chapters = function(manga)
        if not manga.id:match("^[%w_-]+$") then error("invalid series id", 0) end
        local result = {}
        for page = 1, 30 do
            local data = get("/titles/" .. manga.id .. "/chapters", {
                language = "en", sort = "number", order = "desc", page = page, limit = 200,
            })
            for _, entry in ipairs(data.items) do
                result[#result + 1] = { id = tostring(entry.id), number = entry.number }
            end
            if not data.meta or page >= data.meta.lastPage then
                return util.items(result, "no English chapters found")
            end
        end
        error("chapter list exceeded 30 pages", 0)
    end,
    pages = function(chapter)
        if not chapter.id:match("^%d+$") then error("invalid chapter id", 0) end
        local results = {}
        for _, entry in ipairs(get("/chapters/" .. chapter.id).data.pages) do
            results[#results + 1] = entry.url
        end
        return util.items(results, "no public page images found")
    end,
})
