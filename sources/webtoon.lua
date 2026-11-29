local util = require("common")
local base = "https://www.webtoons.com"

local function path_for(href, endpoint)
    local path = util.local_path(base, href)
    if path and path:match("^/en/") and path:find("/" .. endpoint .. "?", 1, true) then
        return path
    end
end

local function document(path, options)
    return html.parse(util.get(base .. path, options))
end

return util.plugin({ id = "webtoon", name = "WEBTOON", base = base }, {
    search = function(query)
        if not query:match("%S") then return {} end
        local doc = document("/en/search", { query = { keyword = query } })
        local results, seen = {}, {}
        for _, link in ipairs(doc:select("a._card_item[href][data-title-no]")) do
            local path = path_for(link:attr("href"), "list")
            local number = link:attr("data-title-no")
            local title = link:select_one(".title")
            if path and title and title:text() ~= "" and not seen[number] then
                results[#results + 1] = { id = path, title = title:text(), url = base .. path }
                seen[number] = true
            end
        end
        return results
    end,

    chapters = function(manga)
        local path = path_for(manga.id, "list")
        if not path then error("invalid WEBTOON series address", 0) end
        local series = document(path)
        local entry = series:select_one("#_btnEpisode[href], ._episodeItem a[href*='/viewer?']")
        local viewer = entry and path_for(entry:attr("href"), "viewer")
        if not viewer then error("no public WEBTOON episodes found", 0) end

        -- The desktop viewer includes the episode list on a single page, even for long series.
        local doc = document(viewer)
        local episodes = {}
        for _, row in ipairs(doc:select("#topEpisodeList li[data-episode-no]")) do
            local number = tonumber(row:attr("data-episode-no"))
            local link = row:select_one("a[href]")
            local id = link and path_for(link:attr("href"), "viewer")
            if number and id then
                local title = link:select_one(".subj")
                episodes[#episodes + 1] = { id = id, number = number, title = title and title:text() }
            end
        end
        return util.items(episodes, "no public WEBTOON episodes found")
    end,

    pages = function(chapter)
        local viewer = path_for(chapter.id, "viewer")
        if not viewer then error("invalid WEBTOON episode address", 0) end
        local pages = {}
        for _, image in ipairs(document(viewer):select("#_imageList img[data-url]")) do
            local address = util.url(base, image:attr("data-url"))
            if address then pages[#pages + 1] = address end
        end
        return util.items(pages, "no public WEBTOON episode images found")
    end,
})
