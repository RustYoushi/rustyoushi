local util = require("common")

return function(config)
    local base = config.base
    local api = base:gsub("^https://", "https://api.")
    return util.plugin(config, {
        search = function(query)
            local reply = json.decode(util.get(api .. "/titles/search", { query = { q = query, limit = 24, page = 1 } }))
            local result = {}
            for _, item in ipairs(reply.data.items) do
                local path = util.local_path(base, item.url)
                if path and type(item.id) == "string" and type(item.name) == "string" and item.name ~= "" then
                    result[#result + 1] = { id = item.id, title = item.name, url = base .. path }
                end
            end
            return result
        end,
        chapters = function(manga)
            if not manga.id:match("^[%w_-]+$") then error("invalid series id", 0) end
            local body = json.decode(util.get(api .. "/titles/" .. manga.id .. "/chapters"))
            local result = {}
            for _, entry in ipairs(body.data.chapters) do
                local path = util.local_path(base, entry.url)
                local num = path and util.number(entry.name, path)
                if num then
                    result[#result + 1] = { id = path, number = num }
                end
            end
            return util.items(result, "no public chapters found")
        end,
        pages = function(chapter)
            local doc = html.parse(util.get(util.address(base, chapter.id)))
            local script = doc:select_one("script#__NEXT_DATA__")
            if not script then error("chapter data is missing", 0) end
            local data = json.decode(script:html())
            local result = {}
            for _, image in ipairs(data.props.pageProps.initialChapter.images) do
                local url = util.url(base, image)
                if url then result[#result + 1] = url end
            end
            return util.items(result, "no public page images found")
        end,
    })
end
