local BASE = "https://weebcentral.com"

local function fail(msg)
	error(msg, 0)
end

-- A throttled request (429, 503 or an empty 200) is retried by hon's http.
local function get(url, what, query)
	local res = http.get(url, { query = query })
	if res.status < 200 or res.status >= 300 then
		fail("the site returned HTTP " .. res.status .. " for the " .. what)
	end
	return res
end

-- The path segment after `/<prefix>/` in an absolute or relative href.
local function id_after(href, prefix)
	local marker = "/" .. prefix .. "/"
	local at = href:find(marker, 1, true)
	if at == nil then
		return nil
	end
	local id = href:sub(at + #marker):match("^[^/?#]*")
	if id == "" then
		return nil
	end
	return id
end

local function search(query)
	local res = get(BASE .. "/search/data", "search", {
		text = query,
		limit = "20",
		display_mode = "Minimal Display",
	})
	local doc = html.parse(res.body)
	local results = {}
	for _, a in ipairs(doc:select("article a[href]")) do
		local id = id_after(a:attr("href"), "series")
		if id then
			local h2 = a:select_one("h2")
			local title = h2 and h2:text() or a:attr("data-tip")
			if title and title ~= "" then
				table.insert(results, { id = id, title = title, url = BASE .. "/series/" .. id })
			end
		end
	end
	if #results == 0 and not res.body:find("No results found", 1, true) then
		fail("could not find the search results")
	end
	return results
end

local function chapters(manga)
	local res = get(BASE .. "/series/" .. manga.id .. "/full-chapter-list", "chapter list")
	local doc = html.parse(res.body)
	local links = 0
	-- The list runs newest first; hon keeps the first row of each number.
	local list = {}
	for _, a in ipairs(doc:select("a[href]")) do
		local id = id_after(a:attr("href"), "chapters")
		if id then
			links = links + 1
			local label = a:select_one("span.grow > span")
			local text = label and label:text()
			if text and text:lower():sub(1, 6) ~= "volume" then
				-- The number at the end of the label: "Chapter 12", "Punch 55.5", "Official Scans 239".
				local m = regex.match([[(\d+(?:\.\d+)?)\s*$]], text)
				if m then
					local time = a:select_one("time[datetime]")
					table.insert(list, {
						id = id,
						number = m[1],
						published = time and date.parse(time:attr("datetime"), "rfc3339"),
					})
				end
			end
		end
	end
	if links == 0 then
		fail("could not find the chapter list")
	end
	if #list == 0 then
		fail("could not find chapter numbers")
	end
	return list
end

local function pages(chapter)
	local res = get(BASE .. "/chapters/" .. chapter.id .. "/images", "chapter images", {
		is_prev = "False",
		current_page = "1",
		reading_style = "long_strip",
	})
	local urls = {}
	for _, img in ipairs(html.parse(res.body):select("#chapter-images img[src]")) do
		local src = img:attr("src")
		if src:sub(1, 4) == "http" then
			table.insert(urls, src)
		end
	end
	if #urls == 0 then
		fail("could not find chapter images")
	end
	return urls
end

return {
	id = "weebcentral",
	name = "WeebCentral",
	lang = "en",
	api = 1,
	version = 1,
	headers = {
		["User-Agent"] = hon.browser_ua,
		["Referer"] = BASE .. "/",
	},
	search = search,
	chapters = chapters,
	pages = pages,
}
