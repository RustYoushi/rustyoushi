local common = require("common")

local readers = {
    keyoapp = {
        search_path = "/series", query = "q",
        links = "#searched_series_page > button:not([data-type='Novel']) a[href]",
        chapters = "#chapters > a[href]:not(:has(img[alt*='Coin'])), #chapters > div:not(:has(img[alt*='Coin'])) a[href]",
        images = "#pages > img",
    },
    mangathemesia = {
        search_path = "/manga", query = "title",
        links = ".utao .uta .imgu a[href], .listupd .bs .bsx a[href], .listo .bs .bsx a[href]",
        chapters = ".bxcl li a[href], .cl li a[href], #chapterlist li a[href], li:has(.chbox .eph-num) a[href]",
        images = "#readerarea img",
    },
    madara = {
        search_path = "/", query = "s", opts = { post_type = "wp-manga" },
        links = ".post-title a[href], .manga-title a[href]",
        chapters = "li.wp-manga-chapter a[href]",
        images = ".reading-content .page-break img, .reading-content li.blocks-gallery-item img, .reading-content .text-left img",
    },
}

local function script_pages(base, document)
    for _, script in ipairs(document:select("script")) do
        local text = script:html()
        local src = script:attr("src")
        if src and src:find("^data:text/javascript;base64,dHNfcmVhZGVy") then
            text = base64.decode(src:match("base64,(.+)"))
        end
        local match = regex.match([[["']?(?:images|imageUrls)["']?\s*[:=]\s*(\[\s*"(?:[^"\\]|\\.)*"(?:\s*,\s*"(?:[^"\\]|\\.)*")*\s*\])]], text)
        if match then
            local result = {}
            for _, href in ipairs(json.decode(match[1])) do
                local address = common.url(base, href)
                if address then result[#result + 1] = address end
            end
            if #result > 0 then return result end
        end
    end
    return {}
end

local function keyo_pages(base, document)
    local cdn
    for _, script in ipairs(document:select("script")) do
        local match = regex.match([[realUrl\s*=\s*`[^`]+//([^/]+)]], script:html())
        if match then
            cdn = "https://" .. regex.replace([[\$\{[^}]*\}]], match[1], "") .. "/uploads/"
            break
        end
    end
    local pages = {}
    if cdn then
        for _, image in ipairs(document:select("#pages > img[uid]")) do
            local uid = image:attr("uid")
            if uid ~= "" then pages[#pages + 1] = cdn .. uid end
        end
    end
    return #pages > 0 and pages or common.images(base, document, "#pages > img")
end

return function(config)
    local base = config.base
    local spec = readers[config.family]
    local chapter_selector = config.chapters or spec.chapters
    return common.plugin(config, {
        search = function(query)
            local params = { [spec.query] = query }
            for key, value in pairs(spec.opts or {}) do params[key] = value end
            local text = common.get(base .. (config.search_path or spec.search_path), { query = params })
            local result, seen = {}, {}
            for _, link in ipairs(html.parse(text):select(config.links or spec.links)) do
                local path = common.local_path(base, link:attr("href"))
                local title = link:attr("title") or link:text()
                if config.family == "keyoapp" and not title:lower():find(query:lower(), 1, true) then
                    title = ""
                end
                if path and title ~= "" and not seen[path] then
                    result[#result + 1] = { id = path, title = title, url = base .. path }
                    seen[path] = true
                end
            end
            return result
        end,
        chapters = function(manga)
            local address = common.address(base, manga.id)
            local document = html.parse(common.get(address))
            local links = document:select(chapter_selector)
            if #links == 0 and config.family == "madara" then
                local body = common.request("post", address:gsub("/$", "") .. "/ajax/chapters/", {
                    headers = { ["X-Requested-With"] = "XMLHttpRequest" }, body = "",
                })
                links = html.parse(body):select(chapter_selector)
            end
            local result = {}
            for _, link in ipairs(links) do
                local path = common.local_path(base, link:attr("href"))
                local label = link:text()
                if path and not label:lower():find("upcoming", 1, true) then
                    local number = common.number(label, path)
                    if number then result[#result + 1] = { id = path, number = number } end
                end
            end
            return common.items(result, "no public chapters found")
        end,
        pages = function(chapter)
            local address = common.address(base, chapter.id)
            local options = config.family == "madara" and { query = { style = "list" } } or nil
            local document = html.parse(common.get(address, options))
            local result = config.family == "keyoapp" and keyo_pages(base, document)
                or common.images(base, document, config.images or spec.images)
            if #result == 0 and config.family == "mangathemesia" then result = script_pages(base, document) end
            return common.items(result, "no public page images found")
        end,
    })
end
