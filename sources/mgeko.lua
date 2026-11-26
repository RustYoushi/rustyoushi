local util = require("common")
local base = "https://www.mgeko.cc"

return util.plugin({ id = "mgeko", name = "MangaGeko", base = base }, {
    search = function(query)
        local doc = html.parse(util.get(base .. "/search/", { query = { search = query, results = 1 } }))
        local result = {}
        for _, row in ipairs(doc:select(".novel-item")) do
            local link = row:select_one("a[href]")
            local title = row:select_one(".novel-title")
            local id = link and util.local_path(base, link:attr("href"))
            if id and title then result[#result + 1] = { id = id, title = title:text(), url = base .. id } end
        end
        return result
    end,
    chapters = function(manga)
        local address = util.address(base, manga.id):gsub("/+$", "") .. "/all-chapters/"
        local doc = html.parse(util.get(address))
        local result = {}
        for _, row in ipairs(doc:select("ul.chapter-list > li")) do
            local link = row:select_one("a[href]")
            local title = row:select_one(".chapter-title, .chapter-number")
            local id = link and util.local_path(base, link:attr("href"))
            local number = id and title and util.number(title:text():gsub("%-eng%-li$", ""), id)
            if number then result[#result + 1] = { id = id, number = number } end
        end
        return util.items(result, "no public chapters found")
    end,
    pages = function(chapter)
        local doc = html.parse(util.get(util.address(base, chapter.id)))
        local pages = {}
        for _, image in ipairs(util.images(base, doc, "#chapter-reader img")) do
            if not image:find("credits-mgeko.png", 1, true) then pages[#pages + 1] = image end
        end
        return util.items(pages, "no public page images found")
    end,
})
