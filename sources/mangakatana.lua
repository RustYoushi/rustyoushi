local BASE = "https://mangakatana.com"

local function fail(msg)
	error(msg, 0)
end

-- MangaKatana answers rapid repeat requests with an empty 200; hon's http retries those.
local function get(url, what, query)
	local res = http.get(url, { query = query })
	if res.status < 200 or res.status >= 300 then
		fail("the site returned HTTP " .. res.status .. " for the " .. what)
	end
	return res
end

local HOST = BASE:match("^https?://([^/]+)"):lower()

-- The path of an href on this site, without query or fragment: a URL on the site's host, or a
-- path with one leading `/`. Anything else (another host, `//host/...`, a relative path) is nil.
local function path_of(href)
	local host, path = href:match("^https?://([^/?#]+)(/.*)$")
	if host then
		if host:lower() ~= HOST then
			return nil
		end
	elseif href:match("^/[^/]") then
		path = href
	else
		return nil
	end
	return path:match("^[^?#]*")
end

local function manga_id(path)
	local id = path:match("^/manga/([^/]+)")
	if id == nil or id == "" then
		return nil
	end
	return id
end

local function manga(id, title)
	return { id = id, title = title, url = BASE .. "/manga/" .. id }
end

-- What hon reads as a chapter number: digits, optionally a dot and more digits.
local function chapter_number(s)
	if s and (s:match("^%d+$") or s:match("^%d+%.%d+$")) then
		return s
	end
	return nil
end

local function search(query)
	local res = get(BASE .. "/", "search", { search = query, search_by = "book_name" })
	local doc = html.parse(res.body)
	-- A single hit redirects straight to the manga page.
	local path = path_of(res.url)
	if path and path:sub(1, 7) == "/manga/" then
		local id = manga_id(path)
		if id == nil then
			fail("unexpected manga page path " .. path)
		end
		local heading = doc:select_one("h1.heading")
		local title = heading and heading:text() or ""
		if title == "" then
			fail("could not find the manga title")
		end
		return { manga(id, title) }
	end
	-- An empty result list still renders an (empty) #book_list.
	if doc:select_one("#book_list") == nil then
		fail("could not find the search result list")
	end
	local results = {}
	for _, a in ipairs(doc:select("#book_list .item h3.title a")) do
		local href = a:attr("href")
		local p = href and path_of(href)
		local id = p and manga_id(p)
		local title = a:text()
		if id and title ~= "" then
			table.insert(results, manga(id, title))
		end
	end
	return results
end

local function chapters(m)
	local res = get(BASE .. "/manga/" .. m.id, "manga page")
	local doc = html.parse(res.body)
	if doc:select_one("div.chapters") == nil then
		fail("could not find the chapter list")
	end
	-- The list runs newest first; hon keeps the first row of each number.
	local list = {}
	for _, row in ipairs(doc:select("div.chapters table tr")) do
		local a = row:select_one("div.chapter a")
		local href = a and a:attr("href")
		local path = href and path_of(href)
		if path then
			local text = a:text()
			local by_text = regex.match([[(?i)chapter\s+([\d.]+)]], text)
			local number = by_text and chapter_number(by_text[1])
			if number == nil then
				local by_href = regex.match([[/c([\d.]+)$]], path)
				number = by_href and chapter_number(by_href[1])
			end
			if number then
				local title = text:match("^[^:]*:(.*)$")
				title = title and title:match("^%s*(.-)%s*$")
				if title == "" then
					title = nil
				end
				local updated = row:select_one("div.update_time")
				table.insert(list, {
					id = path,
					number = number,
					title = title,
					published = updated and date.parse(updated:text(), "%b-%d-%Y"),
				})
			end
		end
	end
	return list
end

local function pages(chapter)
	local res = get(BASE .. chapter.id, "chapter page")
	-- The image list sits in an inline script; search only the scripts.
	local scripts = {}
	for _, s in ipairs(html.parse(res.body):select("script")) do
		table.insert(scripts, s:text())
	end
	local js = table.concat(scripts, "\n")
	local named = regex.match([[data-src['"],\s*(\w+)]], js)
	if named == nil then
		fail("could not find chapter images (image array name)")
	end
	local name = named[1]
	local array = regex.match("(?s)var\\s+" .. regex.escape(name) .. [=[\s*=\s*\[(.*?)\]]=], js)
	if array == nil then
		fail("could not find chapter images (array " .. name .. ")")
	end
	local urls = {}
	for _, q in ipairs(regex.find_all([=[['"]([^'"]+)['"]]=], array[1])) do
		table.insert(urls, q[1])
	end
	if #urls == 0 then
		fail("could not find chapter images (array " .. name .. " is empty)")
	end
	return urls
end

return {
	id = "mangakatana",
	name = "MangaKatana",
	lang = "en",
	api = 1,
	version = 2,
	headers = {
		["User-Agent"] = hon.browser_ua,
		["Referer"] = BASE .. "/",
	},
	search = search,
	chapters = chapters,
	pages = pages,
}
