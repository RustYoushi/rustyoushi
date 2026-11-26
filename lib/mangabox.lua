local util = require("common")

return function(config)
    local base = config.base
    return util.plugin(config, {
        search = function(query)
            local path, params = "/search", { q = query, page = 1 }
            if config.legacy then
                local slug = query:lower():gsub("[^%w]+", "_"):gsub("^_", ""):gsub("_$", "")
                if slug == "" then return {} end
                path, params = "/search/story/" .. slug, { page = 1 }
            end
            local result, seen = {}, {}
            local doc = html.parse(util.get(base .. path, { query = params }))
            for _, link in ipairs(doc:select("div.grid > div.group h3 a[href], .story_item h3 a[href], .list-comic-item-wrap h3 a[href], .list-truyen-item-wrap h3 a[href]")) do
                local id = util.local_path(base, link:attr("href"))
                if id and link:text() ~= "" and not seen[id] then
                    result[#result + 1] = { id = id, title = link:text(), url = base .. id }
                    seen[id] = true
                end
            end
            return result
        end,
        chapters = function(manga)
            local slug = manga.id:match("^/manga/([%w_-]+)/?$")
            if not slug then error("invalid series id", 0) end
            local body = json.decode(util.get(base .. "/api/manga/" .. slug .. "/chapters", { query = { limit = -1 } }))
            local result = {}
            for _, chapter in ipairs(body.data and body.data.chapters or {}) do
                if type(chapter.chapter_slug) == "string" and type(chapter.chapter_num) == "number" then
                    result[#result + 1] = { id = "/manga/" .. slug .. "/" .. chapter.chapter_slug, number = chapter.chapter_num }
                end
            end
            return util.items(result, "no public chapters found")
        end,
        pages = function(chapter)
            local doc = html.parse(util.get(util.address(base, chapter.id)))
            local images = util.images(base, doc, "div[data-page] > img, .container-chapter-reader > img")
            if #images > 0 then return images end
            for _, script in ipairs(doc:select("script")) do
                local text = script:html()
                local cdn = regex.match([[\bcdns\s*=\s*\[\s*"([^"]+)"]], text)
                local paths = regex.match([=[\bchapterImages\s*=\s*(\[[^\]]+\])]=], text)
                if cdn and paths then
                    local host = util.url(base, cdn[1]:gsub("\\/", "/")):gsub("/+$", "")
                    for _, path in ipairs(json.decode(paths[1])) do
                        images[#images + 1] = host .. "/" .. path:gsub("^/+", "")
                    end
                    break
                end
            end
            return util.items(images, "no public page images found")
        end,
    })
end
