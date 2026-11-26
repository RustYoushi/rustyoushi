local API = "https://api.mangadex.org"
local FEED_LIMIT = 500

local function fail(msg)
	error(msg, 0)
end

-- A JSON value that is neither missing nor null.
local function present(v)
	return v ~= nil and v ~= json.null
end

-- A changed API is an error, not an empty list.
local function unexpected(path)
	fail("the API sent unexpected data for " .. path)
end

-- An entry of `data` with an id and an attributes table.
local function entry(item, path)
	if type(item) ~= "table" or type(item.id) ~= "string" or type(item.attributes) ~= "table" then
		unexpected(path)
	end
	return item.attributes
end

-- hon's http retries 429 and 503, waiting as long as MangaDex's X-RateLimit-Retry-After says.
local function api_get(path, query)
	local res = http.get(API .. path, { query = query })
	if res.status < 200 or res.status >= 300 then
		fail("the API returned HTTP " .. res.status .. " for " .. path)
	end
	local ok, data = pcall(json.decode, res.body)
	if not ok or type(data) ~= "table" then
		unexpected(path)
	end
	return data
end

local function sorted_values(map)
	local keys = {}
	for k in pairs(map) do
		table.insert(keys, k)
	end
	table.sort(keys)
	local values = {}
	for _, k in ipairs(keys) do
		table.insert(values, map[k])
	end
	return values
end

local function manga_ref(item, path)
	local attrs = entry(item, path)
	local title = attrs.title
	if type(title) ~= "table" then
		unexpected(path)
	end
	local alt_en = {}
	for _, alt in ipairs(present(attrs.altTitles) and attrs.altTitles or {}) do
		if alt.en then
			table.insert(alt_en, alt.en)
		end
	end
	local titles = sorted_values(title)
	local display = title.en or alt_en[1] or titles[1]
	if display == nil then
		return nil
	end
	local alts, seen = {}, {}
	for _, list in ipairs({ alt_en, titles }) do
		for _, t in ipairs(list) do
			if not seen[t] then
				seen[t] = true
				table.insert(alts, t)
			end
		end
	end
	return {
		id = item.id,
		title = display,
		alt_titles = alts,
		url = "https://mangadex.org/title/" .. item.id,
	}
end

local function search(query)
	local resp = api_get("/manga", {
		title = query,
		limit = "20",
		["availableTranslatedLanguage[]"] = "en",
		["order[relevance]"] = "desc",
	})
	if type(resp.data) ~= "table" then
		unexpected("/manga")
	end
	local results = {}
	for _, item in ipairs(resp.data) do
		local m = manga_ref(item, "/manga")
		if m then
			table.insert(results, m)
		end
	end
	return results
end

local function chapters(manga)
	-- Several groups may upload the same number: keep the one with the most pages.
	local best, order = {}, {}
	local offset = 0
	while true do
		local path = "/manga/" .. manga.id .. "/feed"
		local resp = api_get(path, {
			["translatedLanguage[]"] = "en",
			["order[chapter]"] = "asc",
			limit = FEED_LIMIT,
			offset = offset,
			includeExternalUrl = "0",
		})
		if type(resp.data) ~= "table" or type(resp.total) ~= "number" then
			unexpected(path)
		end
		for _, item in ipairs(resp.data) do
			local a = entry(item, path)
			local pages = present(a.pages) and a.pages or 0
			-- Chapters that link out to an official publisher have no pages here.
			if not present(a.externalUrl) and pages > 0 then
				local number = present(a.chapter) and a.chapter or "0"
				local valid = number:match("^%s*%d+%s*$") or number:match("^%s*%d+%.%d+%s*$")
				local key = valid and tonumber(number)
				if key and (best[key] == nil or best[key].pages < pages) then
					if best[key] == nil then
						table.insert(order, key)
					end
					local title = present(a.title) and a.title or nil
					if title and not title:find("%S") then
						title = nil
					end
					best[key] = {
						pages = pages,
						chapter = {
							id = item.id,
							number = number,
							title = title,
							published = present(a.publishAt) and date.parse(a.publishAt, "rfc3339") or nil,
						},
					}
				end
			end
		end
		offset = offset + FEED_LIMIT
		if offset >= resp.total then
			break
		end
	end
	table.sort(order)
	local list = {}
	for _, key in ipairs(order) do
		table.insert(list, best[key].chapter)
	end
	return list
end

local function pages(chapter)
	local path = "/at-home/server/" .. chapter.id
	local resp = api_get(path)
	local ch = resp.chapter
	if type(resp.baseUrl) ~= "string" or type(ch) ~= "table" or type(ch.data) ~= "table" or type(ch.hash) ~= "string" then
		unexpected(path)
	end
	local base = resp.baseUrl:gsub("/+$", "")
	local urls = {}
	for _, file in ipairs(ch.data) do
		table.insert(urls, base .. "/data/" .. ch.hash .. "/" .. file)
	end
	return urls
end

return {
	id = "mangadex",
	name = "MangaDex",
	lang = "en",
	api = 1,
	version = 2,
	-- MangaDex allows about 5 requests per second per IP; at-home has its own limit,
	-- which hon's retry on 429 waits out.
	requests_per_second = 5,
	search = search,
	chapters = chapters,
	pages = pages,
}
