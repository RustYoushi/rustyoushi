local M = {}

function M.request(method, address, options)
    local response = http[method](address, options)
    if response.status < 200 or response.status >= 300 then
        error("HTTP " .. response.status .. " from " .. address, 0)
    end
    return response.body
end

function M.get(address, options)
    return M.request("get", address, options)
end

function M.url(base, href)
    if type(href) ~= "string" then return nil end
    href = href:match("^%s*(.-)%s*$")
    if href:match("^https?://") then return href end
    if href:sub(1, 2) == "//" then return "https:" .. href end
    if href:sub(1, 1) == "/" then return base .. href end
end

function M.local_path(base, href)
    local address = M.url(base, href)
    if address and address:sub(1, #base + 1) == base .. "/" then
        return address:sub(#base + 1)
    end
end

function M.address(base, path)
    local relative = M.local_path(base, path)
    if not relative then error("invalid series or chapter address", 0) end
    return base .. relative
end

function M.items(value, message)
    if #value == 0 then error(message, 0) end
    return value
end

function M.number(label, path)
    local match = regex.match([[(?i)(?:chapter|episode|ch\.?|ep\.?)\s*[-:# ]*([0-9]+(?:\.[0-9]+)?)]], label or "")
    if not match then
        match = regex.match([[(?i)(?:chapter|episode|ch|ep)[/-]([0-9]+(?:[.-][0-9]+)?)\b]], path)
    end
    if not match then
        match = regex.match([[^\s*#?([0-9]+(?:\.[0-9]+)?)\s*$]], label or "")
    end
    return match and (match[1]:gsub("-", "."))
end

function M.images(base, document, selector)
    local result, seen = {}, {}
    for _, image in ipairs(document:select(selector)) do
        for _, attr in ipairs({"data-src", "data-lazy-src", "data-original", "src"}) do
            local address = M.url(base, image:attr(attr))
            if address and not address:lower():find("placeholder", 1, true) then
                if not seen[address] then
                    result[#result + 1], seen[address] = address, true
                end
                break
            end
        end
    end
    return result
end

function M.plugin(config, handlers)
    return {
        id = config.id, name = config.name, lang = "en", api = 1, version = 1,
        nsfw = config.nsfw or false, requests_per_second = 3,
        headers = { ["User-Agent"] = hon.browser_ua, Referer = config.base .. "/" },
        search = handlers.search, chapters = handlers.chapters, pages = handlers.pages,
    }
end

return M
