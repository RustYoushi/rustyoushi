local util = require("common")

return function(config)
    local base, api = config.base, config.api
    local function get(path, query)
        return json.decode(util.get(api .. path, { query = query, headers = { Accept = "application/json", Origin = base } }))
    end
    return util.plugin(config, {
        search = function(query)
            local result = {}
            for _, item in ipairs(get("/series/search", { q = query, page = 1, perPage = 20 }).data) do
                result[#result + 1] = { id = item.slug, title = item.title, url = base .. "/series/" .. item.slug }
            end
            return result
        end,
        chapters = function(manga)
            if not manga.id:match("^[%w_-]+$") then error("invalid series id", 0) end
            local path = "/series/" .. manga.id .. "/chapters"
            local result = {}
            for page = 1, 25 do
                local response = get(path, { page = page, perPage = 100, sort = "desc" })
                for _, item in ipairs(response.data) do
                    if item.requiresPurchase ~= true and type(item.number) == "number" then
                        result[#result + 1] = { id = path .. "/" .. item.slug, number = item.number, title = type(item.title) == "string" and item.title or nil }
                    end
                end
                if page >= (response.totalPages or 1) then
                    return util.items(result, "no public chapters found")
                end
            end
            error("chapter list exceeded 25 pages", 0)
        end,
        pages = function(chapter)
            if not chapter.id:match("^/series/[%w_-]+/chapters/[%w._-]+$") then error("invalid chapter id", 0) end
            local data = get(chapter.id)
            if data.requiresPurchase == true then error("chapter is locked", 0) end
            local result = {}
            for _, image in ipairs(data.images or {}) do
                result[#result + 1] = image.url
            end
            return util.items(result, "no public page images found")
        end,
    })
end
