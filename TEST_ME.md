# Manual Test Steps — Flickr's map, Location in Flickr uploads, Spots within a place, Flickr groups, Place locations, Browse by subject, places, Aircraft videos, Sharper videos, Burst videos, Duplicates and bursts, Face video a photo a year or one year, The face video (you order the photos with no date by dragging), Edit suggestions and Send to Camera Raw for up to 10 photos, Flight matching review: a group's photos as a grid at Accept, Flight matching review: change the keywords before accepting, Flightradar24: a refused registration is not asked again, Flight matching review: Accept tags the photo; the date tree, Flight matching review: plain words, the photo beside the list, replace on accept, Flight matching: Show its day and back, Flight matching (export, import, review), Remove several AI tags at once, Read aircraft on one photo finds its flight, A RAW's later edits reach its JPG, Edited photos folders inside a library folder, Send to Camera Raw, Edited photos folders, An edited JPG shows up by itself, Upload to Flickr: aircraft title, description and the Keepsake tag, The Import button says why it is greyed out, Right-click menus stay inside the window, The photo menu acts on the photo right-clicked, Aircraft report: the Waiting for review tile, The grid fills the window after an empty view, Aircraft report By year: photos naming nothing, The face report, Add route: one accept for the same aircraft, Report grids follow tagging, Ask in plain English, Aircraft photos still to fill in, Read aircraft: a fin at two airlines, Show its day and Back to aircraft, Read aircraft with AI: the aircraft the photo is of, Read aircraft with AI: every marking and a search online, Read registration with AI: your hint, Read aircraft: a read with only a fin is not dismissed, Read aircraft: small and widely spaced letters, Greyed-out menu entries say why, Read registration with AI, Read aircraft: a fin with no airline read, A render run that ends on its own, Drop photos on the aircraft or face tree, Faster keyword edits, Read aircraft: a US registration with a letter read for a digit, Read aircraft: Chinese registrations with a letter between digits, The macOS DMG, The Mac app with its helpers, FFmpeg for macOS, Upgrading the Windows installer, Copyright and licence, Help and the version in Settings, The sidebar tree by face, The sidebar tree by aircraft, Read aircraft: the flag after a Canadian registration, Aircraft report: lines with no airline open, Read aircraft again for a folder, Read aircraft: a registration from the fin, Read aircraft: the fin table, Read aircraft: fin numbers read, Read aircraft: a big aircraft in a large photo, Read aircraft: a burst is one shot and a registration one letter off, Read aircraft: registrations missing a letter, Add route chooses OpenSky or Flightradar24 by date, Add route: one OpenSky question per aircraft, routes typed by hand, HTTPS through an antivirus, About and licences, Third-party notices, Upload to Flickr, Fill in route keywords, the flight report, OpenSky's limit, Add route's flight in or out not seen, National aircraft registers, Flightradar24 for new registrations, Look up aircraft on Flightradar24, Add route from Flightradar24, a code typed and a photo's time zone, Eastern clock, Ask again, Transponder codes from OpenSky's database, A photo asked about is read next, Add route, The aircraft's age, Aircraft report drill-down, Read aircraft shows what a picked photo read and Read again, Thumbnails that cannot be made are not tried again, Read aircraft reads only the text on the aircraft, Read aircraft lists only what can be accepted, Sortable report columns, Read aircraft: neighbours accepted, the list order, A month with fewer than 31 days, Aircraft report, Read aircraft: misread registrations, the same-shot slider, Tag with AI to the same shot, Read aircraft: online lookup, the same plane, its burst, Read aircraft: the review window, Read aircraft reads more of what is painted, The sidebar tree keeps its place, Edit suggestions, Read aircraft for a folder or dates, Read aircraft, Face matching tuned, Faces step 5 (People in the Inspector, faces in the viewer), Faces step 4 (names in the sidecars), Faces step 3 (Name and find), Faces step 2 (searching photos for faces), Faces step 1 (the face models), Which AI tagged it, Tag with AI to All, Tags in the search bar, Tag with AI (Claude, ChatGPT or Gemini), Helpers end with the app, On-device AI (tags and same-day duplicates), Selecting many items to edit, Faster thumbnails on a network drive, Report rows open their photos, A full cache keeps the thumbnails, Scan again one folder (right-click), Previous and next in the viewer, No "database is locked" during a backlog, Older video types in added folders, Start-up while the library opens, Library report, Background fingerprints for added folders, Adding a large folder (saved as it goes), Viewer information panel, Calendar without empty days, Faster zoom, Thumbnail sizes and the zoom slider, Automatic card import, Folder tree, All metadata, Calendar tree, Open in menu, Add a folder in place, and The photo menu acts on the photo right-clicked

Test on **Windows 11** and **macOS 14+**. Paths below are Windows examples; on macOS use a folder such as `~/Pictures/2025`.

Start the app from source (`cd app/ui; pnpm tauri dev`), or from `scripts\keepsake.bat` on Windows. **Close any running Keepsake first.**

---

## Flickr's map

Windows and macOS. First choose who can see your locations at https://www.flickr.com/account/geo/privacy/.

1. Right-click **one** photo taken at a public place with coordinates → **Upload to Flickr…**. **Show on Flickr's map** is ticked. Upload it. Expected: "Flickr's map: added", and its Flickr page shows a map at that place.
2. Open the window on a photo taken at home. Expected: "Not put on Flickr's map: taken at a private place".
3. **Tools → Report → Flickr**. Expected: how many uploaded photos are on the map, can be added, or are at a private place. **Put … photos on the map** adds them; the count goes up as it works.

## Location in Flickr uploads

Windows and macOS alike. Needs Flickr signed in. Nothing is sent until you click Upload.

1. Right-click an aircraft photo from a public place, such as an airport → **Upload to Flickr…**.
   - **Expected:** **Location as tags** and **Location in the description** are ticked. The tags have the spot, place, city, province and country. The description ends with "Taken at …" and coordinates.
2. Untick each.
   - **Expected:** the location leaves the tags, then the description. Text you typed yourself stays.
3. Close, and do the same with a photo taken at home.
   - **Expected:** only the city, province and country, and "Home". No address, no coordinates.
4. In **Tools → Place locations**, click **Edit…** on a private place and change **Called on Flickr**. Click **Save** and open the upload window for one of its photos.
   - **Expected:** the new words are in the tags and description. Left empty, only the city, province and country are.
5. Upload a photo from home as **Private**, and look at it on Flickr.
   - **Expected:** no map and no GPS data. The photo file on your disk is unchanged.

## Spots within a place

Windows and macOS alike.

1. Open **Tools → Place locations** and click **Spots…** on a place, such as an airport. Type a spot, press Enter, type another, and click **Save**.
   - **Expected:** the place says **Spots:** and both names. It is still one place.
2. In the grid, select a few photos of that place and look at the inspector.
   - **Expected:** under Place name is **Spot**, which offers the two. Click the box and pick one: it is saved and stays in the box. The photos have the keyword `Place|Spot|…` beside their place.
3. Type a new name in **Spot** on another photo of the place. One with a slash, such as Runway 23/5, is kept as Runway 23-5.
   - **Expected:** it is offered from then on, for this place only.
   - Then click the box again and pick another. **Expected:** the list has every spot of the place, and the new one takes the old one's place. Try it with more than 50 photos selected too: the box keeps the name while they are saved.
4. Open **Tools → Report → Location** and open the place's arrow.
   - **Expected:** its spots with their counts, and **No spot** last. A name opens its photos.
5. Back in **Spots…**, change the name of a used spot. The line below says how many photos change. Click **Save**.
   - **Expected:** its photos have the new name. **Remove** and Save takes a spot off its photos.
6. Give one of the photos another **Place name**.
   - **Expected:** its spot is gone. The photo files themselves are not changed by any of this.

---
7. Click **Spots…** again and paste coordinates from a map beside a spot that is on some photos. Click **Save** there, then **Save** at the top.
   - **Expected:** the spot says "(own coordinates)". In the inspector, its photos have those coordinates, and the place's other photos have the place's. Photos whose camera saved a location keep it.
8. Clear the spot's coordinates and save both again.
   - **Expected:** its photos have the place's location again, or none when the place has none.

## Flickr groups

Windows and macOS alike. Needs the internet, and Flickr signed in (Settings → Flickr).

1. Open **Tools → Report → Flickr → Groups** and click **Download my groups**.
   - **Expected:** it counts the groups, a second or two each. You can leave the screen and come back. Then your groups are listed, those you run first, with members, photos, yours in it, and limits.
2. Click **Groups I run**, type in **Find a group**, and click a group's name.
   - **Expected:** the list narrows, and the browser opens the group.
3. Right-click a photo with tags → **Upload to Flickr…** and choose **Public**.
   - **Expected:** under its tags, **Groups it fits** lists groups, each with the tags that say so. None is ticked. With **Private** chosen the list is gone.
4. Remove a tag, or add one.
   - **Expected:** the groups follow, a moment later.
5. Tick one group you run, then **Upload**.
   - **Expected:** when the photo is uploaded, the group is listed under it as **added**, and the photo is in it on Flickr. A group whose admin checks photos says **waiting for the group's admin**.

---

## Place locations: photos on the map by their place name

Windows and macOS alike. Needs the internet, and photos with a Country, City and Place name whose camera saved no location.

1. Open **Tools → Place locations**.
   - **Expected:** your places are listed by country, then city, then place name, each with how it stands (such as Accepted or Private) under its name.
2. Type part of a place's name, city, address or spot in **Find a place**, without its accents.
   - **Expected:** only the places with those words stay. Open one's photos and come back: the words are still there. Clear them, and all places are back.
3. Choose **List by what to do next**.
   - **Expected:** your places are listed under **Not looked up yet**. Those with "home" in them are under **Private**, with nothing to tick. Those with only a country are under **Nothing to look up**. The line above says how many photos are left alone.
4. Untick a place, then click **Look up**.
   - **Expected:** it counts up, a little over a second a place. The unticked place stays under Not looked up yet. The others move to **Check what was found**, or to **Not found**.
5. Click **Show on map** on one.
   - **Expected:** your browser shows the spot on OpenStreetMap.
6. Click **Accept** on one that is right. On another, click **Coordinates…** and paste a pair copied from a map. On a third, click **No location**.
   - **Expected:** each moves to **Accepted** or **No location**. No photo has changed yet.
7. Click **Save**.
   - **Expected:** it counts the photos. In the inspector, a photo of an accepted place has a Location with "(from the place)" after it. A photo whose camera saved a location has the same one as before.
8. Close Keepsake, open it and the screen again.
   - **Expected:** everything found and accepted is still there, and nothing is looked up again.
9. Click **Take off** on an accepted place, then **Save**.
   - **Expected:** its photos have no Location any more.
10. Open **Place search settings** and untick **Allow looking up places online**.
   - **Expected:** Look up is greyed out. Tick it again.
11. Click **Edit…** on a place, type an **Address** and click **Save**, then **Look up**.
   - **Expected:** the address is under the place's name, and what is found is for the address.
12. Click **Edit…** on your home, type its address and click **Save**. Then click **Coordinates…**, paste its spot and click **Use**, then **Save** at the top.
    - **Expected:** home stays under **Private**, with no Show on map. Its photos have a Location in the inspector. Their `.xmp` files have no `exif:GPSLatitude`, and Upload to Flickr does not suggest its place as a tag.
13. Click **Edit…** on your home and choose **Public**, then **Save**.
    - **Expected:** it leaves **Private**. Choose Private again if you want it so.
14. Click **Edit…** on a place, change its **Place name** and click **Save**.
    - **Expected:** the line above Save says how many photos change. Afterwards the inspector and Report → Location show the new name on all of them.
15. Click **Edit…** on a place in a city with several, and change the **City**.
    - **Expected:** a tick box, not ticked, offers to change the city's other places too. Click **Save**: only this place has the new city. Change it back the same way.

## Burst videos: copies of one press

Windows and macOS alike. Needs photos taken with DRO or white balance bracketing by a camera that writes whole seconds only (such as an A7 III), already looked at by On-device AI.

1. Open **Tools → Burst videos** and look for those photos.
   - **Expected:** a run taken at about one press a second is not in the list. Quicker ones are, with a third of the photos.
2. Look at the same photos in the library.
   - **Expected:** all of them are still there.
3. Open an ordinary burst.
   - **Expected:** it has all its photos, as before.

## Burst videos: even steps

Windows and macOS alike. Needs a burst of about 7, 8 or 9 photos a second, such as a plane passing trees or buildings.

1. Open **Tools → Burst videos**, open that burst, keep **Hold it steady** ticked and the speed at real, and make the video.
   - **Expected:** what is behind the plane goes by evenly, with no small jerk every few photos. The video lasts as long as the burst did.
2. Make it again at half speed, and with **Play in reverse**.
   - **Expected:** just as even.
3. Untick **Hold it steady** and make it again.
   - **Expected:** as before: every photo whole, and the plane moves about in the frame.

## Split one name into several people

Windows and macOS alike. Needs several people named together, such as "The kids".

1. Open **Tools → Names** and click **Split…** beside that name.
   - **Expected:** first the faces that look like people already named, with their name in the box; then groups that look alike.
2. Untick any wrong face in a group, type the right name and click **Name**. Click **Undo** within 2 seconds, then **Name** again.
   - **Expected:** Undo saves nothing. The second time, the faces leave the page and the count goes down.
3. Click **Sort again**.
   - **Expected:** more faces of the person just named are offered under their name.
4. Open a photo that also has someone else in it.
   - **Expected:** the child has the new name and the other person kept theirs.

## Flight matching: missing details

Windows and macOS alike.

1. Open **Tools → Flight matching → Missing details**.
   - **Expected:** how many aircraft photos have something missing, and how many lack each of flight number, From, To and airline.
2. Tick **Only photos that have part of a flight already**, then **Save as CSV…** and open the file.
   - **Expected:** one line per photo with its photo_id; what is missing is blank.
3. On two lines, fill in a blank flight number, From or To. On another, change an airline that is there. Save it as CSV and click **Choose file…**.
   - **Expected:** the two photos would be filled in; the changed airline is listed under Left as it is.
4. Click **Fill in 2 photos**, then look at those photos' keywords.
   - **Expected:** the new keywords are there (an airport with its country), and the others are as before.
5. Choose the same file again.
   - **Expected:** There is nothing in this file to fill in.

## Flight matching: two scroll bars

Windows and macOS alike. Needs imported flight matches.

1. Open **Tools → Flight matching → Review** and click **Accept…** or **This one…** on a flight with many photos.
   - **Expected:** the flights and the pictures each have their own scroll bar. Scrolling the pictures reaches the last one and the flights stay where they are, and the other way round.
2. Make the window narrower, then pick another date.
   - **Expected:** both still scroll by themselves; the other date starts at its first flight.

## Add route on today's photos

Windows and macOS alike. Needs Add route set up with a Flightradar24 API token.

1. Run **Add route** on 20 or more photos of different aircraft from the last days.
   - **Expected:** a new aircraft about every 7 seconds. If Flightradar24 asks to slow down, the window says at what time it goes on, it does, and no photo fails because of it.
2. Take or import photos from the last 3 hours before midnight UTC (7 PM in Toronto in winter) and run **Add route** on them at once.
   - **Expected:** they wait, and the window says from when they are looked up. The other photos go on. Leave Keepsake open until then, or open it later: they are looked up by themselves.

## Names

Windows and macOS alike. Needs some people named.

1. Open **Tools → Names**, correct a name in its box and click **Save 1 change**, then **Undo**.
   - **Expected:** nothing is changed; the box keeps what you typed.
2. Press Enter in the box and wait.
   - **Expected:** a line says in how many photos the name changed. **By face**, the photos' tags and Search have the new name; the old one is gone.
3. Give one name the name of someone else.
   - **Expected:** it is saved only after you tick that they are the same person. If both are in the same photos, it says so.
4. Change the name of someone with thousands of photos and close Keepsake while it runs. Open it again and wait a minute.
   - **Expected:** the change is finished: only the new name is left.

## Match faces

Windows and macOS alike, with **Recognise faces** on, some people named, and photos of them with faces not named yet.

1. Open **Tools → Match faces**.
   - **Expected:** each person with the faces that look like them, all ticked. Above, how many matched, and how many matched nobody.
2. Click a wrong face, then **Confirm … as …** under that person, then **Undo**.
   - **Expected:** the face gets a ✕. Nothing is saved.
3. Click **Confirm …** again and wait 2 seconds.
   - **Expected:** a line says how many were named. The face with the ✕ is not offered as that person again. The photos named are under the person in **By face**.
4. Click **Confirm all** at the top.
   - **Expected:** everyone's remaining faces are named.
5. Import new photos of someone named, and wait until they are searched for faces.
   - **Expected:** a notice says how many faces look like people you have named; **Match faces** opens them.

## Location report

Windows and macOS alike. Needs photos with Country, City or Place name (the inspector).

1. Open **Tools → Report → Location**.
   - **Expected:** your countries with photos, videos, first and last day; above the table, how many items have no location.
2. Click the arrow beside a country, then beside a city.
   - **Expected:** its cities, then its places. The lines under a country add up to its own number.
3. Click a name, then **Report** at the top.
   - **Expected:** as many items as the line said; back in the report, the same lines are open.
4. Type part of a place in **Find…**, then click **Export to CSV…**.
   - **Expected:** the place shows with its city and country. The file has every place, whatever is in Find.

## Not a face in Name and find

Windows and macOS alike, with **Recognise faces** on.

1. Right-click a photo with a face → **Name and find…**, pick a face and click **Not a face**, then **Undo**.
   - **Expected:** nothing changes.
2. Click **Not a face** again and wait 2 seconds.
   - **Expected:** the face is gone from the window, and does not come back when you open it again.
3. Name a face and click **Name and find**. Among the faces found, click one and then **Not a face**.
   - **Expected:** after 2 seconds it is gone; **Confirm** names only the others.

## When the graphics card hangs

Windows and macOS alike. A real hang cannot be made on purpose; the automatic tests stand in for it.

1. Run **Read aircraft** on a folder of aircraft photos.
   - **Expected:** the photos are read. If the graphics card hangs on the way, reading goes on, slower; Settings then says it runs on the **processor (CPU)** until Keepsake is restarted, and no photo fails with a GPU error.
2. In Settings, turn off **Use the graphics card when possible**, restart Keepsake and read a few photos.
   - **Expected:** they are read on the processor.

## Face video: a better choice of face

Windows and macOS alike.

1. Click **By face**, right-click a person with many photos → **Make a face video…**
   - **Expected:** the days appear within seconds. Some have the mark ◌, and a line says in how many photos the face is small.
2. Click a day with several photos.
   - **Expected:** **Best** is on the first. If another one is used, it says **Fits its neighbours**. Clicking a photo uses that one.
3. Click **Leave them out**.
   - **Expected:** the days with ◌ are left out and the line is gone. **Put back all days** undoes it.
4. Make the video twice: with **Even out the light** ticked, and without.
   - **Expected:** with it, the faces change less from dark to bright and from yellowish to bluish. Without it, each photo is as it was taken. The photos themselves do not change.
5. With an old photo in which the face is small, make the video with **Show soft photos smaller** ticked, and without.
   - **Expected:** with it, that photo is smaller, over a blurred background, with the eyes where the others have them. Without it, it fills the frame.

## Browse by subject

Windows and macOS alike. Needs photos tagged by the on-device AI (Tag photos).

1. Above the sidebar tree, click **By subject**.
   - **Expected:** groups such as **Animals** and **Nature** with their counts, then **Not sure** and **No subject yet**. No photo of an aircraft or of people is in them.
2. Open **Animals** and click a subject, then a year and a month under it.
   - **Expected:** the grid shows as many items as the line says, each time.
3. Open **Not sure**, click a guess, select some photos that are wrong and drag them onto the right subject.
   - **Expected:** the label says **Tag 3 photos: Animals › Cat**; the photos leave Not sure, are under that subject, and have it as keyword.
4. Give a photo with no people the person's name **monkey**, then look under **Animals**.
   - **Expected:** it is under **Wildlife**. Named **dog**, it is under **Dog**.
5. Restart Keepsake.
   - **Expected:** By subject is still shown, open where you left it.

## Country, city and place name

Windows and macOS alike.

1. Select one photo and show the inspector (Ctrl+I, or Cmd+I on a Mac). Type a country, a city and a place name, pressing Enter after each.
   - **Expected:** the fields keep them, and the keywords below show **Place|Country|…** and so on.
2. Select several photos, that one among them.
   - **Expected:** the fields say **Mixed**. Type a city and press Enter: all of them have it, and no other city.
3. Empty the City field and press Enter.
   - **Expected:** the city is gone from all of them; the country stays.
4. In the search bar, pick the country under **Tag**.
   - **Expected:** the photos with that country.

## Aircraft videos

Windows and macOS alike. Needs photos with a registration (Read aircraft).

1. Tools → **Aircraft videos**. In **One aircraft**, type a registration in **Find** and click it.
   - **Expected:** after a few seconds, one picture for each day, oldest first, and how long the video will be.
2. Click a picture, then another of its photos; click **Use Keepsake's pick**; click **Leave it out of the video**.
   - **Expected:** the picture changes, changes back, and is then faint and says **Left out**; the length is shorter.
3. Drag a picture to another place, then click **Undo my order**.
   - **Expected:** it goes where the blue line shows, then back by date.
4. Click **Make video**, choose where to save it and play the file.
   - **Expected:** every aircraft is in the middle, about the same size, not cut off, never mirrored, with its registration, airline, type and date at the bottom left. The photos blend into each other.
5. Choose **An airline**, click one, and choose a **Type**.
   - **Expected:** one picture of each aircraft, then only those of the type. **Pictures** can also be one a year or a day.
6. Start a large airline and click **Stop**; start making a video and click **Stop**.
   - **Expected:** both stop; no video and no `.part` file is left.
7. Choose an airline with **Not used:** under the pictures and click **photos with two registrations**.
   - **Expected:** the library shows those photos, as many as the link said. Remove the wrong registration from one, then click **← Back to aircraft videos**: the same airline is open and the number is one lower.
8. Leave the screen and come back to the same aircraft.
   - **Expected:** your changes are still there.

## Sharper videos

Windows and macOS alike.

1. Tools → **Burst videos**, open a burst of RAW photos, leave **Size** on **HD** and make the video.
   - **Expected:** fine detail (registration, windows) is clearly sharper than in a video made before, the movement is smoother, and the colours are those of the photos. Making it takes longer than before.
2. Make it again with **Size** **4K**.
   - **Expected:** more detail still on a 4K screen or zoomed in; a bigger file.
3. Make a face video in **HD**, then in **4K**.
   - **Expected:** sharper than before, skin colours natural. The 4K one is 2160 × 2160.
4. Unplug the photos' drive and make a face video.
   - **Expected:** it is still made, from the previews.

## Database backup

Windows and macOS alike.

1. Tools → **Backup**.
   - **Expected:** two choices, **Photos and videos** and **Database only**, each saying what it copies.
2. Click **Database only**, then **Browse…**, and choose an empty folder on another drive.
   - **Expected:** **Back up by itself** is ticked, **Once a day**, 7 days, 4 weeks. "No database backups here yet."
3. Click **Back up database now**.
   - **Expected:** it says what it is doing (up to about two minutes on a large library), then the backup is listed with its date and size. The folder holds no photo or video.
4. Give a photo a new tag. Click **Restore…** beside the backup, then **Restore database and restart**.
   - **Expected:** Keepsake restarts by itself; the tag is gone, everything else is there. The library's `backups` folder has a `before-restore-…` folder.
5. Choose **Once a week**.
   - **Expected:** the two numbers now say **Keep the last (weeks)** and **Then one a month for (months)**. **Once a day** puts days and weeks back.
6. Leave Keepsake open the next day.
   - **Expected:** a new backup is made by itself within a few minutes.
7. Unplug the drive and leave Keepsake open on a day without a backup.
   - **Expected:** "Your database was not backed up", once; it is made after you plug the drive in.

## Burst videos

On **Windows** and **macOS**.

1. Open **Tools → Burst videos**.
   - **Expected:** bursts are listed, newest first, with counts for Aircraft, People and Other.
2. Choose **Aircraft**, click a burst, then **Flip through**.
   - **Expected:** its photos are shown one after another. The same shot is not there twice.
3. Leave **Hold it steady** ticked, click **Make burst video** and choose where to save it. Play the file.
   - **Expected:** it runs smoothly, about as long as the burst took. The plane does not jump about in the frame, and no edges of photos show; the video shows a little less than the photos. With a plane that passes buildings or trees, the plane keeps its shape and there is one of it, and signs behind it are not doubled. Then make it again with **Hold it steady** unticked: the photos are whole, and the jumps are back. Look for smears around propellers and where something passes in front.
   - Watch the nose, wing tips and tail between the photos: no part of the plane fades or is left behind (e.g. the burst of A7402559).
   - Try a plane in a plain sky too, and a burst with a lot of light change.
4. Make it again at **Quarter speed**, with one photo left out, and make one of **People**.
   - **Expected:** slower and still smooth.
5. Start another and click **Stop**.
   - **Expected:** no video and no `.part` file is left.
6. Tick **Play in reverse**, click **Flip through**, then make the video.
   - **Expected:** both run from the last photo to the first.
7. Tick three bursts in the list, one of them with upright photos.
   - **Expected:** they show in a strip above the list, oldest first, with their photos and length together. Drag one to another place (or use the left and right arrow keys): the order changes. The × takes one out.
8. Leave a photo out of one of them, click **Make one video of these** and play the file.
   - **Expected:** the bursts follow one another in your order with a clean cut. The upright one is whole, black beside it.
9. Tick **Play in reverse** beside **Make one video of these** and make it again.
   - **Expected:** the numbers in the strip turn around. The video starts with the last photo of the last burst and ends with the first photo of the first one.
10. Beside it, set **Speed** to **2× speed**, then **1.5× speed**, and make the video at each.
    - **Expected:** the length shown gets shorter, and each video lasts about that long.
11. Set **Sound** to **Propeller plane** and click **Listen**, then make a video of two bursts.
    - **Expected:** you hear a few seconds of a propeller plane. In the video it comes nearer and goes away once for each burst, with no click at the cut. In reverse it still runs forwards.
12. Choose **My own sound…** and pick a video in which a plane flies past. Then pick a video without sound.
    - **Expected:** the loudest part of the first is in the middle of each burst, and your file is not changed. The second says that no sound could be read, and no video is made.

## Duplicates: the same moment only, and you decide

1. Open **Tools → Duplicates** and pick a day on which you photographed many aircraft.
   - **Expected:** only small groups, each of one moment. Photos minutes apart are never together.
2. Move **Taken within** to 10 seconds, then to 1.
   - **Expected:** a little later, more groups, then fewer. Go to another screen and back: the slider is where you left it.
3. Click a photo.
   - **Expected:** it shows on the right. Nothing is marked.
4. Tick **Keep** on two photos of a group of three and click **Keep the ticked (2), not the others**.
   - **Expected:** two say Kept, one Not kept. **Undo** takes it back.
5. Pick a day that says **marks left**, if there is one.
   - **Expected:** a note says how many photos are marked "not kept" for nothing. **Take these marks off** clears them, and they are back in the library with Hide duplicates on.

## Duplicates and bursts

1. In **Tools → Duplicates**, scroll the days, the groups and the picture.
   - **Expected:** each scrolls by itself. The picture you click is big on the right, and its tags and rating can be changed there.
2. Keep one photo of a group taken in a burst, and tick **Hide duplicates in the library**.
   - **Expected:** the others are gone from **All items**. Untick **Hide duplicates** in the toolbar: they are back. In Explorer or Finder the files are all still there.
3. Tick it again and open that burst in **Burst videos**.
   - **Expected:** all its photos are there. Make the video, then look at Duplicates: your choices are the same.

## Face video: the dates you entered for photos with no date

1. In Tools → **Report → No date**, enter a year for a few photos of one person (Windows and macOS).
2. Right-click that person in **By face** → **Make a face video…**, with **Pictures** on **One a day**.
   - **Expected:** in **Photos with no date** each photo has its date under it, oldest first; those with none say **No date** and come last.
3. Drag one into the film strip, and another in between two dated days.
   - **Expected:** both still show their date, and stay where you put them.

## Face video: a photo a year, or one year

1. Click **By face**, right-click a person with photos of many years → **Make a face video…**. Next to **Pictures** choose **One a year**.
   - **Expected:** one photo for each year, most from around the month named in **Time of year**. Choose another month: some change.
2. In **Report → No date**, type a year for one of their photos, and open the video again.
   - **Expected:** that year is there with that photo.
3. Choose **Every day of one year** and a year. Make the video.
   - **Expected:** only days of that year, in order.
4. Choose **One a day**.
   - **Expected:** the video as you had it, with the film strip and your order.

## Face video: primary face only, or all photos

On **Windows** and **macOS**.

1. Click **By face**, right-click a person → **Make a face video…**.
   - **Expected:** **Use** says **Primary face only**, and the days shown are of photos mostly of that person. If some days have none, a line says how many.
2. Choose **All photos**.
   - **Expected:** the count of days grows by that number and the line goes. Close and open again: **All photos** is still chosen.

## Photos with no date

On **Windows** and **macOS**, with faces named in some photos that have no date.

1. Open **Report → No date**.
   - **Expected:** people are listed on the left, the one with the most photos first. A line counts the faces looked at; you can use the page meanwhile.
2. When it is finished, pick someone who was a child in some of the photos.
   - **Expected:** their photos are under ages from younger to older. Some will be wrong.
3. Tick a wrong one and choose the right age under **Put in…**.
   - **Expected:** it moves there. **As they look** puts it back.
4. Tick two photos, type 1987 and click **Set date**.
   - **Expected:** they move to **Dated by you** at the top.
5. Click **Show picture** on a photo, then **← Back to report**. Double-click another photo, then press Esc.
   - **Expected:** the whole photo opens each time, and you come back to the same person, place and ticks.
6. Click **Show picture** again. On the right, change a name and press Enter, and add a keyword. Go back to the report.
   - **Expected:** the photo is now with the new person. In the library the photo has the keyword and the name.
7. Tick two photos and click **Edit tags and names…**. Add a keyword, then click **Done**.
   - **Expected:** both have it.
8. Pick **People together**, then **Nobody named**.
   - **Expected:** the first is by who is in the photos, the second by what they look like (such as Beach or Wedding).
9. Restart Keepsake and open the report again.
   - **Expected:** nothing is looked at again, except faces whose photo had no thumbnail; your changes are still there.

## Pictures of pictures

On **Windows** and **macOS**.

1. Open **Report → Pictures of pictures**.
   - **Expected:** **To check** shows photos of prints, frames and album pages first, then scans. Some will be wrong.
2. Under a real one, type the year the original was taken and press Enter.
   - **Expected:** it leaves To check; **Confirmed** goes up by one and shows it with that year.
3. Type "summer" under another and press Enter.
   - **Expected:** a message says it is not a date; nothing is saved.
4. Tick a few that are wrong and click **They are not**.
   - **Expected:** they leave To check and are under **Not one**. Tick one there and click **Check again**: it is back in To check.
5. Select any photo in the grid and look at the inspector.
   - **Expected:** a **Picture of a picture** button. Click it: a date box appears, and the photo is under Confirmed in the report.
6. Restart Keepsake.
   - **Expected:** the answers and dates are still there; the photo's own date has not changed.

## Don't know them

On **Windows** and **macOS**, with **Recognise faces** on.

1. Open **Report → Faces**. Under **Not grouped**, tick a stranger and click **Don't know them**.
   - **Expected:** "Marking 1 face Don't know them…" with **Undo** for 2 seconds. Click Undo: nothing changes. Click it again and wait: "1 face marked Don't know them.", the face leaves the list and the count of faces with no name drops by one.
2. Click **Group again**, or restart Keepsake and open the report.
   - **Expected:** the face is not back.
3. Open that photo and press **P**.
   - **Expected:** the stranger has a grey dotted box. Click it → **Put back with the faces with no name**: the box is dashed white again and the face is back in the report.

## The primary face

On **Windows** and **macOS**, with **Recognise faces** on and some people named.

1. Open a photo of one person with others smaller behind, and press **P**.
   - **Expected:** the main person's face has a ★ before the name; the others have none.
2. Open a posed group photo and press **P**.
   - **Expected:** usually nobody has a ★.
3. Click one of the faces → **Make primary**.
   - **Expected:** it gets the ★. Click it again → **Make secondary**: nobody has it. **Choose the primary face automatically** goes back to how it was.
4. Click **By face**, right-click a person → **Show where they are the primary face**.
   - **Expected:** only photos mostly of that person, fewer than their count in the tree. Photos where they are small or one of a group are not there.
5. Restart Keepsake and open the photo from step 3 after making a face primary.
   - **Expected:** your choice is still there.

## Help: faces and aircraft

On **Windows** and **macOS**.

1. Open **Help** and type `faces:` in Find.
   - **Expected:** the six face topics are shown, opened: find the faces, name many at once, find every photo of one person, the primary face, make a video, a day is missing from the video.
2. Type `aircraft:` instead.
   - **Expected:** the six aircraft topics, from reading a registration to matching flights outside Keepsake.
3. Follow one topic step by step, for example **Faces: name many faces at once**.
   - **Expected:** every button and menu it names is where it says, with the same name.

## Import: new photos are searched for faces

On **Windows** and **macOS**, with **On-device AI** and **Recognise faces** on (Settings).

1. Import a few new photos with people in them, then open Settings → Recognise faces.
   - **Expected:** without pressing anything, the count of photos searched goes up by the photos imported. "Search all" does not count them any more.
2. Open **Report → Faces**.
   - **Expected:** the new faces are among those with no name, to be named as before. Nothing was named by itself.
3. Turn **Recognise faces** off and import another photo.
   - **Expected:** it is not searched. Turned on again, "Search all" counts it.

## Import: photos imported before are not read again

On **Windows** and **macOS**, with a card whose photos are mostly imported already.

1. Take a few new photos, put the card in, and import them to **one** destination.
   - **Expected:** copying starts within a few seconds (it used to sit at 0 for a minute or more on a full card). Only the new photos are copied; the old ones stay as they were.
2. Optional, with **two** destinations: import a few more.
   - **Expected:** the progress line first counts "Checking files already copied: 1 of …". **Stop** stops it within a file or so.

## The face video

On **Windows** and **macOS**, with **Recognise faces** on (Settings → On-device AI) and at least one person named on faces from several different days (Name and find, then Confirm). Ideally someone photographed over a few years, alone in some photos and with others in some.

1. Sidebar → **By face**. Right-click the person's name (or select it and press the Menu key / Shift+F10).
   - **Expected:** a menu with **Show** and **Make a face video…**. A year or month line under the person, and **Unnamed faces**, have no such menu.
2. Choose **Make a face video…**.
   - **Expected:** a window "Face video: <name>" saying "Choosing the best photo of each day…" with a count and **Stop** (quick if the person has few photos), then a tile per day, oldest first, each showing the person's face, and a line such as "212 days of 212 · 3:32" (1 s a day by default: the slider says "1.00 s per day"). A person you changed anything for before this update keeps the time saved then (0.20 s): move the slider for them.
2a. Drag a **dated** day's tile onto the left half of another: a label says "Put it in place N of the dated days" and a line shows where; let go: it moves there. **Back to date order** appears beside the dates; close and reopen: your order is kept; click Back to date order: the days are in date order again and the button goes. Dragging a dated day onto the film strip does nothing.
3. If the person has confirmed faces in photos with **no date** (scanned prints, say): the window fills nearly the whole screen, with a panel **Photos with no date (N)** and, beside it, a dark **Film strip** saying "Drag photos here one by one, in the order you want, oldest first".
   - **Expected:** the summary counts only dated days: none of the photos with no date is in the video yet. Copies of one photo show once (×2 in a corner); click one: "No date: 2 copies of this photo, shown once, not in the film strip", each copy listed to pick from.
   - Drag a photo into the strip: a label says "Put it in place 1 of the film strip" and the strip is outlined; let go: it is frame 1, gone from the panel, and the summary grows by one day. Drag another onto the left half of frame 1: "Put it in place 1…", it goes first. Drag a third onto the right half of the last frame: it goes last. Drag a frame within the strip to reorder. Drag a frame back onto the panel ("Take it out of the film strip"), or click its ×: it goes back. Esc while dragging drops nothing. After a drag, a click on a photo still opens it.
   - Drag a photo with no date onto the right half of a **dated** day: "Put it in place N of the dated days"; let go: it is right after that day, dashed, marked "No date", and plays there in the video. Hold a drag at the bottom edge of the days: they scroll. Drag it to another place, into the strip, or back to the panel ("Take it out of the video").
   - Close and reopen: the strip is as you left it. Setting a **From** date fades the strip's frames (left out of the video).

**Report → Faces, Faces with no name (both OSes)**
- Open Report → Faces. **Expected:** the report fills the whole width of the window (no empty band on the right), and the faces in the look-alike groups and Not grouped are big (128 px wide, twice the old size), wrapping across the screen. Inside each group the faces run oldest to newest, with the faces from photos with no date first (hover a face: its date, or "No date"). In Not grouped they run newest to oldest, with no date last; the name box is after the first two lines of faces (also after making the window narrower), and stays at the top of the view as you scroll past it. Ticking, naming and Not a face work as before.
- Untick a face, type part of a name, then click **Show picture** under another face. **Expected:** the whole photo fills the window with that face outlined, its file name and date (or "No date") at the top. The outline is on the right face, in upright photos too.
- Click **← Back to report** (then try again with Esc). **Expected:** the report is where you left it: same place, the face still unticked, the name still typed, no grouping again.
- Tick a face or two, type a name and click **Name**. **Expected:** "Naming 2 faces as …" with **Undo** for 2 seconds. Click Undo (then try again with Esc): nothing is named, the ticks and the name stay. Click Name again and wait: after 2 seconds they are named. **Not a face** waits and undoes the same way.
- With many small faces (background people, group photos): **Expected:** most are in look-alike groups now, and Not grouped is much shorter than before. The line above the groups says "at least 60% alike", or more if Name and find is set stricter. Grouping about 16,000 faces takes a few seconds in the installed app (much longer in a development build).
4. Click a day where the person was photographed several times, including with other people.
   - **Expected:** a panel with that day's photos, best first; the first says "Best · alone" when there is a photo of them alone. Group photos say "with others" and come later, unless the solo photos are much worse (turned away, blurred, tiny).
5. Click another photo of that day.
   - **Expected:** it is outlined, the day's tile shows it with a ★, and **Use the best** appears; clicking that goes back.
6. Click **Leave this day out**.
   - **Expected:** the tile fades, the count drops by one, the button reads **Put this day back**. **Put back all days** appears at the top.
7. Set **From** and **To** to a smaller range.
   - **Expected:** days outside it fade and the count and length follow. Clear the dates: all come back (except days you left out).
8. Move the slider to about 0.5 s per day.
   - **Expected:** the text says "0.50 s per day" and the length grows to match.
9. Close the window and open it again for the same person (also try after restarting Keepsake).
   - **Expected:** your left-out days, chosen photos, dates and time per day are as you left them. The library folder has a new file under `recipes\face-videos\`.
10. Click **Make video**.
   - **Expected:** a save dialog suggesting "<Name> <first year>–<last year>.mp4". Save it to your Videos folder. A progress bar "Making the video: day n of N" with **Stop**, then "Saved <path> (N days, length)."
11. Play the video in your usual player.
    - **Expected:** square, 1080 × 1080, no sound; one photo per day oldest to newest, the person's eyes staying in the same place in every frame (head turned upright), a short blend between days, black where a photo does not reach the edge. RAW-only photos may make it slower (each is read at full size once).
12. Start another video and press **Stop** part way.
    - **Expected:** "Stopped: nothing was saved."; no `.mp4` and no `.mp4.part` file in the folder you chose.
13. Tools → **Report** → **Faces**: each person's row has **Face video…**, which opens the same window.
14. Check your photos.
    - **Expected:** no original photo was changed, moved or deleted; the video is a new file and does not appear in the library.

On **macOS**, also check the save dialog and that the video plays in QuickTime Player.
Confirming an address: under **Not found**, click **Confirm address…**, type the address and click **This address is right**.
   - **Expected:** the place moves to **Address confirmed by you**, with the address. Its photos have no location. Do the same on another place with coordinates: it goes to **Accepted**, and **Save** gives its photos the location.

Seeing the photos: click the number of photos beside a place, then **← Back to place locations**.
   - **Expected:** the grid shows exactly those photos, and Back returns to the same place in the list.

---

## Edit suggestions and Send to Camera Raw for up to 10 photos

On **Windows** and **macOS**, with Photoshop (Camera Raw 16 or later) set up in **Settings → Open in** for `.arw` and `.jpg`. Close Photoshop first. Use a copy of a folder you do not mind having new `.xmp` files in, with some RAW-only photos and some JPEGs.

1. Select 11 or more items, right-click one.
   - **Expected:** **Edit suggestions…** is greyed out; hovering it says "Edit suggestions take up to 10 photos at a time: select fewer".
2. Select 5 items: 3 RAW-only photos, 2 JPEGs (and a video, if you like). Right-click → **Edit suggestions…**.
   - **Expected:** the window title says "Edit suggestions: <name> (1 of 5)" (the video is left out); a row of tabs, one per photo, each with a spinner until it is measured. Click each tab: its own suggestions and measurements.
3. Press **Tick all**.
   - **Expected:** every "Send to Camera Raw: …" box is ticked on every tab; each tab shows ✓ and a count; the button reads **Untick all**, and the send button **Send 5 to Camera Raw** (fewer if a photo has nothing to send). Untick one box on one tab: the button goes back to **Tick all**.
4. (With an AI key) press **Ask Claude for all 5**.
   - **Expected:** each tab shows a spinner and then its AI's suggestions; the slider ones have tick boxes.
5. Press **Send 5 to Camera Raw**.
   - **Expected:** the window says "3 RAW have their Camera Raw settings saved beside them … 2 photos have their own preset: in Camera Raw, open Presets > Keepsake and click the one named after the photo … Opening them in Photoshop." Photoshop opens the 3 RAWs **together in one Camera Raw window** (a filmstrip down the left), each with its own sliders moved; not one Camera Raw window after another. The JPEGs open with them only if Photoshop's Camera Raw preferences open JPEGs in Camera Raw; otherwise they open in Photoshop and the preset is applied from Filter → Camera Raw Filter.
6. In Explorer / Finder: a new `<stem>.xmp` beside each RAW; nothing new beside the JPEGs; every original the same size and date. In `%APPDATA%\Adobe\CameraRaw\Settings\Keepsake` (macOS `~/Library/Application Support/Adobe/CameraRaw/Settings/Keepsake`): `Keepsake - <jpeg name>.xmp` for each JPEG.
7. Open a JPEG in Camera Raw (Filter → Camera Raw Filter), **Presets** → **Keepsake** → **Keepsake - <its name>**.
   - **Expected:** exactly that photo's ticked sliders move. **Note** whether the presets were listed straight away or only after restarting Photoshop.
8. Send a different batch of 2 JPEGs.
   - **Expected:** the Keepsake folder now holds only those 2 `Keepsake - …` presets (plus **Keepsake suggestion.xmp** and any preset of your own, untouched).
9. Unplug the drive of one photo of a batch, then send.
   - **Expected:** the others are sent; the line ends "1 photo was not sent: the drive with this photo is not connected."
10. One photo (right-click a single photo): works as before, with the one **Keepsake suggestion** preset.

---

## Flight matching review: a group's photos as a grid at Accept

On **Windows** and **macOS**, with matches imported.

1. On a group of several photos, click **Accept…**.
   - **Expected:** the right side shows all its photos as large thumbnails (scroll for more), each with its file name and time to the millisecond (e.g. `14:19:05.000`), "Accepting N of N photos".
2. Click a thumbnail.
   - **Expected:** that photo, large, with **‹ Back to the photos** and **Reject this one**. Click **Reject this one**, then **Back**: its thumbnail is dimmed with a red ✕.
3. Right-click another thumbnail, choose **Reject**; right-click it again, choose **Accept**.
   - **Expected:** it is rejected, then accepted again; the count follows.
4. Click the main button ("Accept 6 photos, reject 2").
   - **Expected:** "Accepted 6 photos … Rejected 2 photos."; the accepted ones have the keywords, the rejected ones are under Rejected and have no new keywords.

---

## Flight matching review: change the keywords before accepting

On **Windows** and **macOS**, with matches imported.

1. On a group (e.g. the A6-EUT burst of 2022-12-04), click **Accept…**.
   - **Expected:** a box shows **Keywords now** (every keyword the photos have, bold chips with ✕; any the flight disagrees with already struck through) and **Add** (e.g. Registration A6-EUT). ✕ strikes a keyword out (it will be removed); click a struck one to keep it. Nothing is written yet.
2. ✕ one addition; click another to change it; pick **Flight**, type `ek242`, press Enter; pick **To**, type `dxb`, click Add.
   - **Expected:** the chips show Flight EK242, To DXB and **To country United Arab Emirates** (added with the airport). Typing another To replaces both. A code Keepsake does not know (e.g. `82FL`) is added as typed, with no country; **From country** / **To country** can also be picked and typed by hand.
3. Click **Accept 19 photos** (or however many).
   - **Expected:** "Accepted 19 photos. Keywords added …"; every photo of the group has exactly those keywords added, and the one you dropped is not there. Untick a removal before accepting: that keyword stays.
4. On a photo tagged only **From YYZ** (no Flight), click **Accept…** on its flight.
   - **Expected:** **Add** proposes the flight's Registration, Flight, To and To country (everything of it the photo lacks); ✕ any you don't want.
5. **Cancel** instead.
   - **Expected:** nothing written, the group still waiting.

---

## Flight matching review: one decision for a burst

On **Windows** and **macOS**, after importing the file.

1. Review, pick 2022-12-04 in the date tree.
   - **Expected:** the A6-EUT burst is one entry, "19 photos · A7_00620.ARW to A7_00638.ARW · 14:19 to 14:22" (or as many as the file has), not 19 entries.
2. Click it; on the right use › and ‹.
   - **Expected:** "Photo 2 of 19" and so on, each photo with its own keywords.
3. Click Accept.
   - **Expected:** "Accepted 19 photos. Keywords added Registration A6-EUT." and every one of them has the keyword; a photo that already had it is left alone.
4. Change my decision on the entry, then None of these.
   - **Expected:** all 19 back to waiting, then all rejected.
5. Untick **Group same flight, same day**.
   - **Expected:** one entry per photo again.

---

## Flight matching: the file's notes

On **Windows** and **macOS**. Restore the catalog from before the first import (or use a fresh library), then import `keepsake_flight_matches_2019-2022.csv` again.

1. Review, Any decision: find A7_00620 of 2022-12-04 (14:19 local, the A6-EUT series).
   - **Expected:** "A6-EUT · Emirates · A388 · not this flight: the flight data has only its landing at Toronto Pearson from OMDB at 14:09 UTC, about 5 h before this photo. The photo is most likely its departure after that…". No Option 1 repeating the same flight. Accept: only Aircraft|Registration|A6-EUT is added, no From/To.
2. Sure matches, Not decided yet.
   - **Expected:** rows the file marked confirmed but noted "photos may be from elsewhere" are here (not accepted), with a ⚠ line saying the photo may not be from Toronto.
3. A row noting "OpenSky destination 'CLC2' looks like a mis-assigned small field".
   - **Expected:** a ⚠ line says the airport will not be added; accepting adds From but no To keyword for CLC2.
4. The import summary.
   - **Expected:** about 18,095 accepted at import, the rest to check or with no flight.

---

## Flight matching review: Accept tags the photo; the date tree

On **Windows** and **macOS**, with matches imported.

1. Pick a match whose photo has no registration or flight keyword and click **Accept** (or **This one** on an option).
   - **Expected:** "Accepted. Keywords added Registration …, Flight …, From …, To …." The photo panel on the right and the inspector show those keywords at once. The photo file is unchanged.
2. Accept a match whose photo already has the same registration.
   - **Expected:** only what is missing is added (e.g. the route), or "Accepted. The photo already had this flight's keywords."
3. On a match that disagrees, choose **Accept, keep my keywords**.
   - **Expected:** your registration and route stay; nothing of the flight's is added over them.
4. Matches accepted at import (Sure matches, Accepted): click **Add keywords to accepted**.
   - **Expected:** registration and route keywords added where the photo had none; photos with a route of their own are left alone and counted.
5. On the left of the list, the date tree: years with counts, newest first. Click a year, then open it (▸) and click a month and a day.
   - **Expected:** the list shows only that year, month or day; the picked line is highlighted. **All dates** shows everything again; **No date** appears when some photos have no date. Change the filters (To check, Sure matches…): the tree counts follow.
6. Pick a day in the date tree.
   - **Expected:** its matches from the most sure (100%) down; **Order: By date** lists them by time instead.
7. Narrow the window below about 1250 px.
   - **Expected:** the tree and list stay side by side; the photo moves below them.

---

## Flight matching review: plain words, the photo beside the list, replace on accept

On **Windows** and **macOS**. Import a matches file where one photo's registration differs from the one you tagged (the small-album file below does this).

1. Open **Review**.
   - **Expected:** a line like "3 photos matched: 1 sure, 1 probable, 1 with options to pick from. 1 photo disagrees with your keywords." Each match says what was found ("Probably this flight", "2 possible flights: pick the right one") and "Waiting for your decision", with "80% sure". Flights read "Flight AC856 from CYYZ to LFPG · C-GKKM · … · taking off at 18:02 UTC".
2. Look under each flight and option.
   - **Expected:** ✓ "Same registration as your keyword (…)" in green where it agrees, ⚠ "Different registration: you tagged C-GKKN, this flight was C-GKKM" where it differs. Nothing when the photo has no registration or flight keyword.
3. Click a match, or Tab to one and use the up and down arrows.
   - **Expected:** its photo shows large on the right (about 3/5 of the width) with its name, camera time, camera and lens, then **Keywords** (every keyword; aircraft ones outlined) and **On-device AI tags**. A photo whose preview is not made yet says "Making the preview…" and shows it within a few seconds; one on an unplugged drive says so. Narrow the window below about 1000 px: the photo moves under the list.
4. On the match that disagrees, the button reads **Accept, replace my keywords…**. Click it.
   - **Expected:** a box lists "Remove Registration C-GKKN" (struck through) and "Add Registration C-GKKM" (and the route keywords when the flight number differs too). **Cancel** changes nothing.
5. Click **Accept and replace**.
   - **Expected:** "Accepted; the photo's keywords now match this flight." In the inspector (or the panel on the right) the photo now has C-GKKM and not C-GKKN; its other keywords and its caption are unchanged; the photo file's size and date are unchanged (only the sidecar changed). With **All** and **Accepted** it shows ✓ "Same registration as your keyword (C-GKKM)".
6. On another disagreeing match choose **Accept, keep my keywords**.
   - **Expected:** accepted; your keywords stay; the ⚠ line stays.
7. **Change my decision** on the replaced one.
   - **Expected:** it waits again; the replaced keywords stay as they are now (undo them by hand if needed).

---

## Flight matching: Show its day and back

On **Windows** and **macOS**. You need flight matches imported (Tools → Flight matching → Import).

1. In **Review**, set a filter (e.g. **All**, Decision **Accepted**) and scroll down the list. Click **Show its day** on a match.
   - **Expected:** the library opens on that day (Calendar › year › month › day) with **that photo selected** and shown in the inspector. **← Back to flight matching** is beside the heading.
2. Click other photos of the day, or open one in the viewer and close it.
   - **Expected:** the back button stays.
3. Click **← Back to flight matching** (or press Ctrl+D / ⌘D, or right-click a photo → **Back to flight matching**).
   - **Expected:** the Review tab as you left it (same filters, same matches shown), with that match in view, highlighted and focused. Clicking it removes the highlight.
4. Show a day again, then pick another tree in the sidebar (e.g. By folder).
   - **Expected:** the back button goes away (the way back ends once you move on).

## Flightradar24: a refused registration is not asked again

On **Windows** and **macOS**, with a Flightradar24 API token in Settings → Read aircraft and **Look up new registrations on their own** on. Each question costs credits only for an aircraft found, so this costs nothing.

1. Pick a photo and add the keyword `Aircraft|Registration|CS-TXE\` (with the backslash), and on another photo `Aircraft|Registration|ZZ-ZZZ`.
2. Wait two minutes with the app open, then look at the app's log (the `pnpm tauri dev` terminal, or the log file).
   - **Expected:** one `Flightradar24 aircraft batch` line; at most one warning for `ZZ-ZZZ` (if Flightradar24 says it is not a registration; it may instead just find no flight). **No** `render failed: Flightradar24 did not accept the question` line, and nothing repeated every minute after.
   - **Expected:** no question was sent with the backslash: Flightradar24 was asked about `CS-TXE`.
3. Click the `CS-TXE\` photo and look at the inspector's Flightradar24 line.
   - **Expected:** it says asked (not found, or the aircraft if it flew in the last four weeks); the keyword still reads `CS-TXE\` (Keepsake does not change your keywords). The original file is unchanged (size and modified date).
4. Settings → Read aircraft → Flightradar24.
   - **Expected:** no problem shown; New is 0.
5. Turn the network off and add a new registration keyword (`C-FTST`), wait a minute, turn it on again.
   - **Expected:** the batch fails while offline and is tried again once online (network errors still retry).

---

## Flight matching: export, import, review (try it on a small album first)

On **Windows** and **macOS**. Use a handful of aviation photos first (say 10–20 from one day, a mix of `.ARW` and JPEG, from two bodies if you can), not the whole library.

**Before you start.** Note the size and modified date of two of those original files (one `.ARW`) in Explorer / Finder. To keep the trial small, temporarily tag only those photos with a keyword you can find (e.g. `Trial`), or simply export with the box on and look only at that day's rows.

### 1. Export

1. Sidebar → Tools → **Flight matching**. Leave **Only aviation photos** ticked. Click **Export…**.
   - **Expected:** the save dialog suggests `keepsake_flight_export_YYYYMMDD.csv` (today's date). Save it to Documents / Desktop.
2. Watch the screen.
   - **Expected:** "Reading N of M photos…" counts up (Stop is there); then "Saved to …" and the summary: rows exported, with a registration, missing a capture time, the date range, and a table of rows by camera (`SONY ILCE-7M3 #serial`).
3. Open the CSV in a text editor (not Excel first: Excel may change how times and `-` values look).
   - **Expected:** the header is `photo_id,file_name,file_path,capture_datetime_raw,subsec,offset_time_exif,camera_make,camera_model,camera_serial,lens_model,focal_length_mm,gps_lat,gps_lon,registration,fin_or_fleet_number,airline_tag,aircraft_type_tag,keywords,caption,metadata_source,capture_source_note` (the last two are extra; see the notes).
4. Pick one of your trial photos in the file and check it against the camera's own values (right-click the photo → **All metadata**, or ExifTool).
   - **Expected:** `capture_datetime_raw` equals DateTimeOriginal with `-` in the date (`2019:06:01 14:02:33` → `2019-06-01 14:02:33`), **not** shifted to your time zone; `subsec` and `offset_time_exif` as in the file (blank on bodies that do not write them, e.g. the ILCE-6000); `camera_serial` filled for bodies that write it; `focal_length_mm` a number (`400`, `25.1`); `registration` uppercase when you tagged one; `keywords` like `Aircraft/Registration/C-GKKN|Trip/Toronto`; `metadata_source` = `exif`.
5. A RAW+JPEG pair appears **once**; an edited JPG saved beside its RAW does **not** have its own row.
6. Untick **Only aviation photos** and export again.
   - **Expected:** more rows (every photo from 2010 on); nothing before 2010-01-01.
7. Unplug (or disconnect) the drive of a few photos and export again.
   - **Expected:** those rows have an empty `file_path`, `metadata_source` = `catalog`, and the summary says how many came from the catalog.
8. Check the two originals you noted.
   - **Expected:** same size and modified date.

### 2. Make a small matches file

Until the real matching runs, write a small file by hand (UTF-8, in a text editor) with three of your exported `photo_id`s:

```
photo_id,match_status,registration,flight_number,callsign,airline,aircraft_type,origin_icao,destination_icao,event,event_time_utc,camera_offset_applied_minutes,confidence,candidates_json,notes
<id of a photo you tagged C-GKKN>,confirmed,C-GKKM,AC856,ACA856,Air Canada,B789,CYYZ,LFPG,departure,2019-06-01T18:02:33Z,-3,0.9,,
<id of a photo with no registration>,candidate,,,,,,,,,,0,0.4,"[{""registration"":""C-FRSA"",""flight_number"":""AC870"",""origin_icao"":""CYUL"",""destination_icao"":""LFPG"",""confidence"":0.55},{""registration"":""C-FRSB"",""flight_number"":""AC872"",""origin_icao"":""CYUL"",""destination_icao"":""LFPG"",""confidence"":0.35}]",two
<a third id>,confirmed,C-FTJP,AC101,,Air Canada,A320,CYYZ,CYVR,overflight,2019-06-01T18:10:00Z,0,0.95,,
00000000-0000-4000-8000-000000000001,none,,,,,,,,,,,,,
bad-id,none,,,,,,,,,,,,,
```

(The first row deliberately disagrees with the registration you entered.)

### 3. Import: dry run, then import

1. **Import** tab → **Choose file…** → the file.
   - **Expected (dry run, nothing written yet):** "5 rows in the file; 3 to import; 3 new, 0 changed, 0 unchanged."; by status confirmed 2, candidate 1; **1 conflict** naming the photo and "you tagged registration C-GKKN, the match says C-GKKM"; **1 photo_id not in this library**; "line 6: photo_id bad-id is not a Keepsake photo id".
2. Click **Cancel**, open the **Review** tab.
   - **Expected:** "No flight matches imported yet." (the dry run wrote nothing).
3. Choose the file again and click **Import 3 matches**.
   - **Expected:** "Imported 3 matches. The catalog was copied first to …\backups\catalog-before-flight-import-….db". That file exists in the library folder.
4. Look at the photo with the conflict (inspector).
   - **Expected:** its keyword is still `Aircraft|Registration|C-GKKN` and its caption unchanged.
5. Edit the file (change the second row's notes to `three`) and save it, but do **not** preview again — instead choose it and import.
   - **Expected:** the dry run shows 1 changed, 2 unchanged; after import only that photo's match is replaced.

### 4. Review

1. **Review the matches**. Default: **Likely and candidate**, Decision **Waiting**.
   - **Expected:** the candidate photo with its two candidates (55%, 35%).
2. Click **Accept** on the second candidate.
   - **Expected:** it leaves the Waiting list. With **All** and Decision **Accepted**: "Confirmed: AC872 CYUL → LFPG · C-FRSB" and "candidate, candidate 2 accepted".
3. **Conflicts only** → the C-GKKM photo; **Accept** it, then **Review again**, then **Reject all**.
   - **Expected:** each changes its state; your keyword never changes.
4. Decision **Accepted** → **Add route keywords to accepted**.
   - **Expected:** "Route keywords added to N photos". The inspector shows `Aircraft|Flight|AC101`, `Aircraft|From|YYZ`, `Aircraft|To|YVR` (and countries) on the third photo. A photo that already had a route keyword of another flight is left alone and counted as such.
5. On the accepted candidate photo (no registration keyword) click **Add registration keyword**.
   - **Expected:** `Aircraft|Registration|C-FRSB` is added. On a photo that has a registration keyword: an error saying it is not replaced.
6. Upload one accepted photo to Flickr (or open the upload window).
   - **Expected:** the suggested description starts "Flight AC101 from YYZ to YVR …".
7. **Show its day** opens the photo's day in the library.

### 5. Command line (optional)

```
keepsake flights export --out trial.csv
keepsake flights preview matches.csv
keepsake flights import matches.csv          (dry run only, writes nothing)
keepsake flights import matches.csv --yes
keepsake flights status
```

- **Expected:** the same summary and counts as the screen; `import` without `--yes` ends with "dry run only".

### Undo

To go back to before an import: close Keepsake, keep a copy of the library's `catalog.db`, and copy the `backups\catalog-before-flight-import-….db` file over `catalog.db` (delete `catalog.db-wal` and `catalog.db-shm` first). Route keywords you added are in the sidecars and stay.

---

## Remove several AI tags at once

On **Windows** and **macOS**. You need On-device AI on and some photos tagged (right-click a date in the calendar → **Tag photos**).

1. Select one tagged photo. In the inspector's **AI tags**, click two tag names.
   - **Expected:** each picked tag gets a solid red outline; **Remove 2 AI tags** appears with **Clear**.
2. Click **Remove 2 AI tags**.
   - **Expected:** both go at once; the other AI tags stay. Click **Pick all** on another photo: every tag is picked.
3. Select several tagged photos (Shift-click, or drag a rectangle).
   - **Expected:** the inspector shows **AI tags** with each tag on the selection and, for tags not on all of them, "(n of m)", most common first.
4. Pick a wrong tag (e.g. Dog) and click **Remove 1 AI tag from all**.
   - **Expected:** it disappears from the list; select any of those photos alone: Dog is not among its AI tags. Photos that did not have it are unchanged.
5. Select over 50 photos and remove a tag from all.
   - **Expected:** it runs in the background with progress, and the app stays usable.
6. Give one of those photos the keyword Dog, then remove the AI tag Dog from it.
   - **Expected:** the keyword Dog stays.
7. Right-click their date → **Tag photos** again.
   - **Expected:** the removed tags do not come back.
8. Check a photo file in Explorer / Finder.
   - **Expected:** unchanged (same size and date); only its sidecar changed.

---

## Read aircraft on one photo finds its flight

On **Windows** and **macOS**. You need Read aircraft on, and **Find the route online** on with an OpenSky client or a Flightradar24 token saved (Settings → Read aircraft). Use an aircraft photo taken in 2023 or later, e.g. `A7405391.ARW`.

1. Right-click the photo → **Read aircraft** (or select it and press Ctrl+R).
   - **Expected:** the review window reads it; once a registration is shown ticked, "Flight of C-…: Asking OpenSky…" (or Flightradar24) appears, then the route: e.g. **YYZ (Canada) → LHR (United Kingdom)**, the flight number, when the photo was taken in it, and its keywords, ticked.
2. Untick the registration.
   - **Expected:** the flight disappears. Tick it again: it is back, without asking again.
3. Untick one of the flight's keywords (e.g. the flight number) and click **Accept**.
   - **Expected:** the photo gets the aircraft's keywords and the route keywords left ticked, not the one unticked. The photos of the same shot ticked below get them too.
4. If two flights are as near the photo's time, the window asks which; pick one and Accept.
   - **Expected:** only the picked flight's keywords are added.
5. Do the same in the viewer (**Read aircraft** in its toolbar) and with **Read with AI**.
   - **Expected:** the flight is shown the same way.
6. Read a photo from 2022.
   - **Expected:** no flight is asked for or shown.
7. Read a folder, or select two photos and Read aircraft.
   - **Expected:** no flights are shown and none are asked for (Add route stays the way to do many).
8. Turn Find the route online off and read one photo.
   - **Expected:** no flight is shown.
9. Check the photo file in Explorer / Finder.
   - **Expected:** unchanged (same size and date); the keywords are in its sidecar.

---

## A RAW's later edits reach its JPG

On **Windows** and **macOS**. You need a RAW with an edited JPG that took its keywords ("Keywords from A7405391.ARW" in the JPG's inspector), e.g. `A7405391.ARW` and `E:\Pictures\Edited JPEG\JPEG\JPEG\A7405391.jpg`.

1. Select the **RAW** and add a keyword in the inspector, e.g. `Place|Dubai`. Then select the **JPG**.
   - **Expected:** the JPG has `Place|Dubai` too.
2. Select the RAW and remove one of its keywords. Select the JPG.
   - **Expected:** that keyword is gone from the JPG as well.
3. Give the JPG a keyword of its own (e.g. `Edit|Night`), then add another keyword to the RAW.
   - **Expected:** the JPG has the new keyword and still has `Edit|Night`. The RAW does not get `Edit|Night`.
4. Change the RAW's stars, colour label and comment.
   - **Expected:** the JPG shows the same stars, label and comment.
5. Select several photos including the RAW and add a keyword to all of them at once.
   - **Expected:** the JPG gets it too.
6. Change the JPG's stars.
   - **Expected:** the RAW's stars stay as they were.
7. Check both files in Explorer / Finder.
   - **Expected:** the RAW and the JPG are unchanged (same size and date).

---

## Edited photos folders inside a library folder

On **Windows** and **macOS**. This is the owner's layout: the edits folder is inside a folder already in the library, e.g. `E:\Pictures\Edited JPEG` inside `E:\Pictures` (macOS `~/Pictures/Edited` inside `~/Pictures`), with JPGs already in it that Camera Raw or Topaz saved from RAWs in the library.

1. In **Settings → Edited photos folders**, **Remove** the folder if it is listed, then **Add folder…** and choose it again.
   - **Expected:** no "already in the library" message. Within a few seconds to a minute (depending on how many JPGs are there), click one of those JPGs: it has its RAW's keywords and **Keywords** says "from A74….ARW".
2. With nothing selected and the viewer closed, save a new edit from Camera Raw into the folder (`A7405391.jpg`). Note the time.
   - **Expected:** within about 5–10 seconds the JPG appears in the grid by itself with its RAW's keywords and "from A7405391.ARW".
3. Do it again with a photo selected in the grid.
   - **Expected:** the grid waits while the photo is selected (so the selection is not lost); click an empty space to clear the selection and the new JPG appears within a second.
4. Click **Match now**.
   - **Expected:** no error; nothing is copied twice.

---

## Send to Camera Raw

On **Windows** and **macOS**, with Photoshop (Camera Raw 16 or later) set up in **Settings → Open in** for `.arw` and `.jpg`. Close Photoshop before starting. Use a copy of a card or folder you do not mind having a new `.xmp` file in.

1. Right-click a RAW-only photo (say `DSC00001.ARW`, with no `DSC00001.xmp` beside it) that is dark or noisy → **Edit suggestions…**.
   - **Expected:** suggestions such as "Brighten the photo" and "Reduce the noise" each have a tick box "Send to Camera Raw: Exposure +1.20" / "Luminance noise 25, Color noise 25". "Correct the colour cast", "Sharpen it" and "Straighten it" have none. **Send to Camera Raw** is greyed out; hovering it says "Tick the suggestions to send first".
2. Tick two suggestions and press **Send to Camera Raw**.
   - **Expected:** the window says "Camera Raw settings saved as DSC00001.xmp: Photoshop opens the photo with them. Opening it in Photoshop." Photoshop opens the RAW in Camera Raw with those sliders already moved (Light: Exposure; Detail: Manual Noise Reduction Luminance and Color).
   - **Check and note in PROGRESS.md:** every other slider is at its usual default (Sharpening, Lens Corrections, Profile as Camera Raw would set them for this camera). If they are all at 0 instead, say so.
3. In Explorer / Finder, look at the folder.
   - **Expected:** a new `DSC00001.xmp` beside `DSC00001.ARW`; the `.ARW` has the same size and date as before.
4. In Camera Raw, change a slider and press **Done** (so Camera Raw saves into `DSC00001.xmp`). Back in Keepsake, tick a suggestion and press **Send to Camera Raw** again.
   - **Expected:** the window says "DSC00001.xmp already holds settings from Camera Raw or Lightroom, so Keepsake left it alone. The settings are in a preset instead. In Camera Raw, open Presets and click Keepsake > Keepsake suggestion …". Opening the RAW shows your own Camera Raw edit, unchanged.
5. In Camera Raw, open **Presets** (the overlapping circles icon, or Shift+P).
   - **Expected:** a group **Keepsake** with **Keepsake suggestion**; clicking it moves only the sliders ticked in Keepsake. **Note** whether it was listed straight away or only after restarting Photoshop.
6. Right-click a JPEG (a camera JPEG, or a RAW+JPEG pair's JPEG with no RAW) → **Edit suggestions…**, tick one, **Send to Camera Raw**.
   - **Expected:** "The settings are in a preset. …"; nothing new beside the JPEG, and the JPEG is unchanged (same size and date). The preset file is `%APPDATA%\Adobe\CameraRaw\Settings\Keepsake\Keepsake suggestion.xmp` (macOS: `~/Library/Application Support/Adobe/CameraRaw/Settings/Keepsake/Keepsake suggestion.xmp`), and there is only one file there after sending twice.
7. For a RAW+JPEG pair (one item), tick a suggestion and send.
   - **Expected:** the settings go to the RAW's `<stem>.xmp` and Photoshop opens the **RAW**.
8. Ask Claude, ChatGPT or Gemini, then tick one of its suggestions that moves a slider (such as "Lift the shadows") together with one of Keepsake's, and send.
   - **Expected:** both are applied; where both move the same slider, the bigger value is used. Its suggestions that are not slider edits (remove an object, crop) have no tick box.
9. Use a RAW on a card or folder that cannot be written to (a locked SD card).
   - **Expected:** "DSC… .xmp could not be written beside the photo (…). The settings are in a preset instead. …"
10. Remove Photoshop from Settings → Open in for `.arw`, then send.
   - **Expected:** the file is still written, and the line ends "Add Photoshop for this file type in Settings → Open in to open it from here."; nothing opens.

---

## Edited photos folders

On **Windows** and **macOS**. You need a RAW already in the library with keywords, a rating and a label, say `A7405195.ARW` in `E:\Pictures\2025` (macOS `~/Pictures/2025`), and a separate folder where your editors save JPGs, say `D:\Photos\Edits` (macOS `~/Pictures/Edits`).

1. Open **Settings**. Under **Edited photos folders**, click **Add folder…** and choose the edits folder.
   - **Expected:** the folder is listed with **Match now** and **Remove**, and a line says it is being scanned. If it was not in the library, it now is (Folders screen).
2. Open the RAW in Camera Raw (Photoshop) and save it as a JPEG into the edits folder, keeping the name: `A7405195.jpg`. Wait a few seconds.
   - **Expected:** `A7405195.jpg` appears in the grid by itself. Click it: it has the RAW's keywords, stars, label and comment, and **Keywords** says "from A7405195.ARW".
3. Process the same RAW in **Topaz Photo** and save into the edits folder; Topaz adds what it did to the name, e.g. `A7405195-denoise-sharpen.jpg`.
   - **Expected:** the same: it appears with the RAW's keywords and "from A7405195.ARW".
4. If you have two RAWs with the same name from different cards (say `DSC00001.ARW` from two days), save an edit of one of them into the edits folder.
   - **Expected:** it takes the keywords of the RAW taken at the same moment, not the other one.
5. Copy into the edits folder a JPG whose name matches a RAW but that was taken at another time (or rename an unrelated JPG to `A7405195-test.jpg`), then click **Match now**.
   - **Expected:** it shows up without keywords and without "from …". (The scan's problems, shown on the Folders screen if it is open, list it: "a RAW has its name but was taken at another moment or by another camera; no keywords copied".)
6. Click **Remove** next to the folder.
   - **Expected:** the list is empty again. The JPGs stay in the library with their keywords. A new JPG saved there afterwards still shows up (the folder is in the library) but takes no keywords.
7. Check both folders in Explorer / Finder.
   - **Expected:** the RAW and the JPGs are unchanged (same size and date); nothing new beside the RAW.

---

## An edited JPG shows up by itself

On **Windows** and **macOS**. You need a folder already in the library (Folders screen, or an import destination such as `E:\Pictures`; on macOS `~/Pictures/2025`) with a RAW in it, say `A7405195.ARW`, and Photoshop or Topaz Photo set up in **Settings → Open in** for `.arw`.

1. Give the RAW a few keywords (one aircraft and one `People|` name if you have them), 3 stars, a Green label and a comment.
2. Wait at least 15 seconds after Keepsake opens the library (the watcher starts then, to keep start-up fast). Select the RAW and press **Ctrl+O** (macOS: **Cmd+O**) to open it in Photoshop. Save it as a JPEG **in the same folder with the same name**: `A7405195.jpg`. Do not touch Keepsake.
   - **Expected:** within a few seconds of the save finishing, the grid shows `A7405195.jpg` next to the RAW, without **Scan again**. The Folders screen does not pop up a "Scanned …" message.
3. Click the JPG.
   - **Expected:** it is its own item (its file list in the inspector shows only the `.jpg`), with the RAW's keywords, 3 stars, Green and the comment. Next to **Keywords** it says "from A7405195.ARW".
4. Click the RAW.
   - **Expected:** unchanged: still its own item with its keywords and only the `.ARW` in its file list. No "from …" line.
5. Remove one keyword from the JPG, then use **Scan again** on the folder.
   - **Expected:** the keyword stays removed (the RAW's keywords are copied once only), and the JPG and RAW are still two items.
6. Select a photo in the grid (or right-click one and leave its menu open). Save another edit from Photoshop, `A7405196.jpg` beside `A7405196.ARW`.
   - **Expected:** the grid does not jump while the selection or the menu is there. Clear the selection (Esc) or close the menu: the new JPG appears within a second or two.
7. Start an import from a card into the same destination, and save an edited JPG while it runs.
   - **Expected:** the JPG appears after the import finishes, not during it.
8. Copy a camera card that has `DSC00001.ARW` and `DSC00001.JPG` (RAW+JPEG shooting) into a new folder and add that folder.
   - **Expected:** one item per pair, as before (the JPEG with the RAW beside it), with nothing "from …".
9. Check the folder in Explorer / Finder.
   - **Expected:** the RAW and the JPG are unchanged (same size and date). For a folder added in place, nothing new is in it; for an import destination, Keepsake's `A7405195.jpg.xmp` sidecar is beside the JPG.

---

## Upload to Flickr: aircraft title, description and the Keepsake tag

Same on **Windows** and **macOS**. You need Flickr set up and signed in (Settings → Flickr), and an aircraft photo with accepted keywords: a registration, an airline, a type, and a route (Add route), for example Air Canada, Airbus A220-300, C-FDUY, AC409 from YUL to YYZ.

1. Right-click that photo → **Upload to Flickr…**.
   - **Expected:** the title reads **Air Canada - C-FDUY**. A **Description** box under it reads **Flight AC409 from YUL to YYZ on Air Canada using Airbus A220-300 with registration C-FDUY.** The tags include **processed by Keepsake**.
2. Do the same on an aircraft photo with a registration and airline but no route.
   - **Expected:** description **Air Canada Airbus A220-300, registration C-FDUY.** (whatever it has, nothing invented).
3. Give a photo a comment in the inspector, then open the upload window for it.
   - **Expected:** the description is the sentence, a blank line, then the comment.
4. Open the window for a photo with no aircraft keywords.
   - **Expected:** its title is the file name, the description is its comment (or empty), and **processed by Keepsake** is still among its tags.
5. Change a title and a description, remove **processed by Keepsake** from one photo (×), and upload (Private is fine).
   - **Expected:** on Flickr the photo has the title and description as you typed them; the other photos carry the tag **processed by Keepsake** (one tag, with spaces), this one does not.

## The Import button says why it is greyed out

Same on **Windows** and **macOS**. Insert a camera card (or SD card in a reader) so the Import window opens; if it does not, use the import shortcut you normally use.

1. Clear the **Destination** box and the **Second destination** box.
   - **Expected:** **Import N** is greyed out, and beside it in orange: "Can't import yet: choose a destination." Hovering the button shows the same text.
2. Type a folder on your photo drive in **Destination** (for example `D:\Photos`).
   - **Expected:** for a moment "Checking the destination…", then the orange text goes away, a line shows how much space is needed and free, and **Import N** is enabled.
3. Tick **Second destination** and type a folder on the **same** drive (for example `D:\Backup`).
   - **Expected:** "Can't import yet: both destinations are on the same disk; two copies must be on two disks." Untick **Second destination** and Import is enabled again.
4. Click **None** (nothing selected).
   - **Expected:** "Can't import yet: nothing selected." Click **New only** and it is enabled again.
5. Type a destination on a drive that is not connected (for example `Z:\Photos`, or on macOS `/Volumes/Missing/Photos`), then quickly change it back to the good folder from step 2.
   - **Expected:** Import ends enabled and stays enabled; the old answer for the missing drive does not come back.

## Right-click menus stay inside the window

Same on **Windows** and **macOS**. Turn on Read aircraft and set an AI key in Settings, so the photo menu is long.

1. Make the window about 700 pixels tall. Scroll the grid so a full row of photos sits at the bottom of the window. Right-click the **bottom-right** photo, near its bottom edge.
   - **Expected:** the menu opens **upwards** (and to the left) from the pointer, and every entry, the last one included, is on screen and can be clicked. Before this fix its lower entries were cut off below the window.
2. Right-click a photo at the top-left of the grid.
   - **Expected:** as before: the menu opens below and to the right of the pointer, with no flicker.
3. Make the window very short (about 330 pixels) and right-click any photo.
   - **Expected:** the menu fills the window's height and **scrolls**. Scroll with the mouse wheel to the last entry; or press **End**: the last entry is focused and scrolled into view; **↑ / ↓** keep the focused entry in view.
4. Right-click a day or a folder in the sidebar near the bottom of the window, and right-click in the viewer.
   - **Expected:** those menus stay inside the window too.

## The photo menu acts on the photo right-clicked

Same on **Windows** and **macOS**. Turn on Read aircraft in Settings. You need some aircraft photos already read, some not read yet, and a report grid such as Sidebar → **Report** → **Aircraft** → a line with photos waiting.

1. In that report grid, select a photo and accept or change a keyword so that it no longer belongs in the report (it is marked as leaving the grid).
2. Right-click **another** photo further down that has **not** been read yet. Note its file name.
   - **Expected:** the menu may disappear for a moment and come back at the same place while the list is opened again without the leaving photo. The photo you right-clicked stays selected.
3. Choose **Read aircraft**.
   - **Expected:** the window says "Reading…", and the photo it lists is the one you right-clicked (the same file name), with what is read from it now. Before this fix it could list another, older photo with that photo's old reading straight away.
4. Close the window. Insert a camera card (or add a folder) so that an import or scan finishes while you have a photo's right-click menu open, then choose **Read aircraft** (or **Tag with AI…**).
   - **Expected:** it acts on the photo you right-clicked. If that photo is no longer in the list, the menu closes instead.
5. Right-click a photo with nothing going on and choose **Read aircraft**.
   - **Expected:** as before: the menu opens at once and the window reads that photo.

## Aircraft report: the Waiting for review tile

Same on **Windows** and **macOS**.

1. Open **Tools → Report → Aircraft**.
   - **Expected:** the **Waiting for review** tile has a border and a coloured number; hovering it says it opens the review window.
2. Click it.
   - **Expected:** the Read aircraft review window opens, titled with the number waiting (for example "3,160 waiting for review"), latest photos first, 100 at a time (**Show more** adds the rest). Nothing is read: no progress, no new reads.
3. Accept or dismiss a few, close the window and press **Refresh** in the report.
   - **Expected:** the tile's number has gone down by as many.
4. With nothing waiting, the tile is a plain number again and does nothing.

---

## The grid fills the window after an empty view

Same on **Windows** and **macOS**. Maximise the window, with thumbnails set to **Medium**.

1. Type something in the search box that matches nothing (for example `zzz`).
   - **Expected:** "Nothing here. Change the filters, or import a card."
2. Click **Folders** in the sidebar, then **All items**.
   - **Expected:** still the empty message.
3. Clear the search box.
   - **Expected:** the thumbnails fill the whole width of the window, as many per row as before step 1, not two or three on the left.
4. Restore the window to a smaller size, then maximise it again.
   - **Expected:** the number of thumbnails per row follows the window each time.

---

## Aircraft report By year: photos naming nothing

Same on **Windows** and **macOS**. You need some photos tagged Airplane (or Helicopter or Airport) with no airline, type or registration, over more than one year.

1. Sidebar → **Report** → **Aircraft**. Look at **By year**.
   - **Expected:** a **Not named** column; each year's Not named is its Photos less its Named.
2. Click a year (say **2024**).
   - **Expected:** the heading reads "Aircraft photos with nothing named in 2024", and the grid shows exactly that many photos, all from 2024, none naming an airline, type or registration.
3. Click **Report** in the heading. Click **▸** beside 2024.
   - **Expected:** its months appear indented below it (only months with such photos), each with its count; the arrow turns to ▾.
4. Click a month (say **June**).
   - **Expected:** "Aircraft photos with nothing named in June 2024", with that month's count of photos.
5. Back on the report, open 2024 ▸ and June ▸, and click a day.
   - **Expected:** "Aircraft photos with nothing named on 9 June 2024" (that day), with its count.
6. In that grid, name one photo's registration, then click another photo.
   - **Expected:** the named photo leaves and the count goes down by one. Back on the report, the year's, month's and day's Not named counts are one lower.
7. Click **Undated** (if shown).
   - **Expected:** the aircraft photos naming nothing that have no date.

---

## The face report

Same on **Windows** and **macOS**. You need Recognise faces on (Settings → On-device AI), photos searched for faces, a few people named (Name and find), and some faces still unnamed. Note a photo file's size and date first, to check later it was not changed.

1. Tools → **Report** → **Faces**.
   - **Expected:** a table of everyone named, A to Z, with **Photos** and **Faces named**. Each person's Photos matches their count in the sidebar tree **By face**.
2. Click the **Photos** heading, then again.
   - **Expected:** most photos first, then fewest first.
3. Click a name.
   - **Expected:** the heading reads **Report › <name>**, the status bar shows that many items, all of that person, in date order. Click **Report** in the heading: back to the **Faces** report.
4. Read the **Faces with no name** line, then click **Show these photos**.
   - **Expected:** "N faces with no name in M photos."; the grid opens with M items (as **Unnamed faces** in the face tree). Go back to the report.
5. Under it, wait for the groups ("Putting the faces that look alike together…").
   - **Expected:** groups titled **Looks alike · N faces**, biggest first, every crop ticked; **Not grouped** last, nothing ticked. No group has two faces from one photo.
6. In a group of one person, click a crop that is someone else (its tick goes, it dims), type the person's name (names used before are offered), click **Name**.
   - **Expected:** "Named N faces as <name>."; those crops leave the list; the person's row shows more photos and faces named; the unnamed line counts fewer. Open one of those photos: the inspector's People shows the name; its `.xmp` sidecar has `People|<name>`.
7. In **Not grouped**, tick two crops that are not faces (a pattern, a poster) and click **Not a face**.
   - **Expected:** "2 faces marked Not a face."; they leave the list and the unnamed count drops; they are not boxed in the viewer any more.
8. Click **Group again**.
   - **Expected:** the groups are made again from the faces left.
9. Check the photo file from the start.
   - **Expected:** its size and date are unchanged (names go to the sidecar only).

---

## Add route: one accept for the same aircraft

Same on **Windows** and **macOS**. You need Add route set up (Settings → Read aircraft → Find the route online) and several photos of one aircraft (same registration) on one flight, plus a photo of it on another day.

1. Select all those photos → right-click → **Add route…**, and wait for the flights.
   - **Expected:** each photo of that flight offers the same flight.
2. On the first, untick one keyword (say **To country**) and click **Accept**.
   - **Expected:** every photo of that aircraft offered that flight shows **Added: …** with the same keywords (To country left out), and "Also added to N other photos of <registration> on this flight." shows under the bar.
3. Look at the photo from another day.
   - **Expected:** still offers its own flight, not added.
4. A photo of another aircraft offered a flight, and one that already has a different route keyword.
   - **Expected:** both still to accept on their own.
5. Photo files are unchanged (keywords go to the sidecars).

---

## Report grids follow tagging

Same on **Windows** and **macOS**. You need aircraft photos with nothing named (see "Aircraft photos still to fill in" below).

1. Tools → **Report** → **Aircraft** → **Nothing named**. Note the count in the status bar.
2. Select one photo and add `Aircraft|Registration|C-FIVK` in the inspector (Enter).
   - **Expected:** the status bar count goes down by one at once. The photo stays, dimmed, with a blue **✓ done** badge.
3. Add `Aircraft|Airline|Air Canada` to it too.
   - **Expected:** the keyword goes to the same photo (it is still selected).
4. Click another photo.
   - **Expected:** the named photo leaves the grid; the photo you clicked is selected.
5. Name a photo, open it in the viewer (double-click), then close the viewer.
   - **Expected:** it stays while in the viewer and leaves when the viewer closes.
6. Do the same in **No flight** with **Add route** (right-click → Add route → Accept), and in an **Ask** grid (`aircraft with nothing named`).
   - **Expected:** the same: counted out at once, gone when you move on.
7. Back to Tools → **Report** → **Aircraft**.
   - **Expected:** the tiles' counts are lower by the photos named.
8. In the library's date tree (not a report), tag a photo.
   - **Expected:** nothing leaves; grids that are not reports are unchanged.

---

## Ask in plain English

Same on **Windows** and **macOS** (⌘↩ for Ctrl+Enter, ⌘D for Ctrl+D). You need aircraft photos with keywords (airlines, types, registrations, some routes) over a few years.

1. Type `KLM photos from 2019` in the search box (use an airline you have) and click **Ask**.
   - **Expected:** the grid shows that airline's photos from 2019, by date, under **Ask › “KLM photos from 2019”**, with "Understood by this computer as: Photos and videos · 1 January 2019 – 31 December 2019 · with KLM". The search box is empty again.
2. Ask `aircraft with nothing named` and `registrations from 2023 on without a flight`.
   - **Expected:** the same counts as the aircraft report's **Nothing named** and **No flight** tiles.
3. Ask `planes from summer 2024 with 4 stars`, `videos last year`, `undated photos`, `no registration since March 2023`.
   - **Expected:** each understood as said in the line under the heading, and the photos match it.
4. Without an AI set up (no key in Settings → Tag with AI), ask `KLM jumbo`.
   - **Expected:** "Not understood, so searched as words: “jumbo”." under the heading; KLM photos with "jumbo" in a name, comment or tag (often none).
5. With an AI key saved, ask the same, and something the rules cannot know: `the Boeing jets I shot at sunset last winter`.
   - **Expected:** "Understood by Claude as: …" (or ChatGPT, Gemini), a sensible search, a few seconds' wait while **Asking…** shows. No photo is sent.
6. Right-click a photo → **Show its day** (or **Ctrl+D**): its day in the date tree, the photo selected. Right-click → **Back to your question** (or **Ctrl+D**).
   - **Expected:** the question's photos again, the same photo selected, the sidebar on the tree it showed before.
7. Ask `photos from Toronto`, `Boeing 737`, `Air Canada 777 in 2024`, `last summer`, `my best photos`.
   - **Expected:** none comes back empty because of how it was read: Toronto and 777 are searched as words, Boeing 737 finds every 737 type, last summer is June to August 2026, best is 4★ or more.
8. Ask something with no photos (`zebra`).
   - **Expected:** "No photos match this question as it was understood…", not "import a card".
9. Press **Enter** (not Ctrl+Enter) with words in the box.
   - **Expected:** an ordinary word search, as before.
10. Photo files are unchanged.

---

## Aircraft photos still to fill in

Same on **Windows** and **macOS** (⌘D for Ctrl+D). You need some aircraft photos: some with no airline, type or registration keyword, and some from 2023 on with a registration, of which a few have a route added (Add route) and some do not.

1. Tools → **Report** → **Aircraft**.
   - **Expected:** a **To fill in** box under the totals, with **Nothing named** (no airline, type or registration) and **No flight** (registrations from 2023 on), each with a count. **Nothing named** is the aircraft photos less the ones that name something (the "… of … aircraft photos name an airline, type or registration" line).
2. Click **Nothing named**.
   - **Expected:** the library shows those photos as thumbnails, by date, headed "Report › Aircraft photos with nothing named", and as many as the tile said. None has an airline, type or registration keyword in the inspector; each is tagged Airplane or has a keyword under Aircraft.
3. Right-click a photo → **Show its day** (or press **Ctrl+D**).
   - **Expected:** the date tree at that photo's day, everything shot that day, the photo selected.
4. Right-click it → **Back to aircraft** (or **Ctrl+D**); hovering the entry names the grid.
   - **Expected:** the Nothing named grid again, the same photo selected, the sidebar showing the tree it showed before.
5. Name a photo there (add `Aircraft|Registration|…`), go back to the report (the heading's **Report**) and **Refresh**.
   - **Expected:** Nothing named is one less.
6. Click **No flight**.
   - **Expected:** photos from 1 January 2023 on with a registration and no flight, from or to keyword; none from 2022 or undated. Add route on one (right-click → Add route, accept), Refresh the report: one less.
7. Open an airline, type or registration from the report's tables or drill-down, then Show its day and Back.
   - **Expected:** works the same, back to that line's photos.
8. Open a row of the **Library** report (a year) and right-click a photo.
   - **Expected:** no Show its day there.
9. Photo files are unchanged.

---

## Read aircraft: a fin at two airlines

Same on **Windows** and **macOS**. You need a fin table with the same fin at two airlines, for example `Air Canada,545,C-GMLZ` and `Air Canada Express,545,C-FXJF` (Settings → Read aircraft → Fin numbers), and the registrations' types known (the Transport Canada register downloaded in Settings → Read aircraft, or the online lookup on).

1. Open the review of `2026/May/2026-05-31/A7401763.ARW` (right-click → **Read aircraft**), a 737 whose fin 545 is read but whose airline title is not in the picture.
   - **Expected:** the registration **C-GMLZ** is offered "(fin 545, 84%: Air Canada's in your fin table; airline not read)", ticked, with the airline and type the register or lookup gives (Boeing 737 MAX 8). Before, nothing was offered.
2. Do the same with a photo of an Air Canada Express E175 whose fin 545 is read.
   - **Expected:** **C-FXJF** is offered instead.
3. A photo whose fin is at two airlines but whose type is neither read nor tagged, and does not look like either.
   - **Expected:** no registration is offered from the fin, as before.
4. Photos read before need no new read: reopening the review is enough. Photo files are unchanged.

---

## Show its day and Back to aircraft

Same on **Windows** and **macOS** (on a Mac the shortcut is **⌘D** instead of Ctrl+D). You need photos with aircraft keywords (right-click a date → Read aircraft, or keywords such as `Aircraft|Airline|KLM`).

1. In the sidebar pick **By aircraft**, open an airline and a type, and click a registration. Scroll the sidebar down a little and open one or two more lines so the tree is not at its start.
2. Right-click a photo in the grid.
   - **Expected:** under **Open**, an entry **Show its day**. Its tooltip says it shows everything shot that day, with Ctrl+D.
3. Pick **Show its day**.
   - **Expected:** the sidebar switches to **By date**, opened at the photo's year › month, with the photo's **day** highlighted and in view. The grid shows **every** item shot that day (not only aircraft), and the photo you right-clicked is selected and in view, its details in the inspector.
4. Click another day or two in the date tree, then right-click any photo.
   - **Expected:** the menu has **Back to aircraft** instead of Show its day.
5. Pick **Back to aircraft**.
   - **Expected:** the sidebar shows **By aircraft** exactly as you left it: the same lines open, scrolled to the same place, the registration you clicked highlighted. The grid shows that registration's photos again and the photo from step 3 is selected.
6. Click a photo and press **Ctrl+D** (⌘D).
   - **Expected:** as step 3, for that photo. Press **Ctrl+D** again: as step 5.
7. In the details view (Ctrl+3), repeat step 6.
   - **Expected:** the day and the way back open in the details view too.
8. Show its day, then click **By folder** in the switch, then **By date** again and right-click a photo.
   - **Expected:** no Back to aircraft entry (the way back is gone once another tree is shown). Ctrl+D does nothing in the date tree.
9. In **By date** or **By folder**, right-click a photo.
   - **Expected:** no Show its day entry (it is for the aircraft tree).
10. Close and restart Keepsake.
    - **Expected:** the sidebar opens on the tree it showed when closed, open and scrolled as it was.

## Read aircraft with AI: the aircraft the photo is of

Same on **Windows** and **macOS**. You need an API key for Claude, ChatGPT or Gemini in **Settings → Tag with AI**, and the aircraft finder installed (Settings → Read aircraft).

1. Open `2021/June/2021-06-13/A7_06425.ARW` (a Lufthansa A350 nose filling the left half, Air Canada 787s small behind it) or any photo where the main aircraft runs off the edge of the frame and others are in the background.
2. Right-click it → **Read aircraft with Claude** → **Send to Claude**.
   - **Expected:** the review window says it sent a crop of about 3000 px wide (shrunk from the big aircraft), not a narrow strip of the background.
   - **Expected:** Claude's airline is **Lufthansa**, not Air Canada; its reasoning talks about the Lufthansa (its title, "Airbus A350-900 Stuttgart", **XB** on the nose gear door), not a maple leaf.
3. Try the same photo with ChatGPT and Gemini.
   - **Expected:** the same aircraft is read by each.
4. A photo with two aircraft of about the same size: the one the finder is surer of is still sent.

---

## Read aircraft with AI: every marking, the registration worked out, and a search online

Same on **Windows** and **macOS**. You need an API key for Claude, ChatGPT or Gemini in **Settings → Tag with AI**. Each Send makes one paid request, and with **Search online** a second, text-only one with a few web searches. Pick a photo where the registration is not readable but other markings are: a fin at the top of the tail (Air Canada), the last two or three letters on the nose gear door, or a name by the nose.

1. Right-click the photo.
   - **Expected:** the entries read **Read aircraft with Claude** (and ChatGPT, Gemini for the AIs with a key); with no key, one greyed-out **Read aircraft with AI**. In the viewer, the toolbar button beside Read aircraft reads **Read with AI**.
2. Pick **Read aircraft with Claude**.
   - **Expected:** the box says Claude reads every marking it can (registration, fin, part of the registration on a gear door, name, airline, type) and works out which aircraft it is. **Search online when no registration is read surely** is ticked the first time.
3. Press **Send to Claude** and wait for the answer in the review window.
   - **Expected:** under Claude's line, a list of what it read and where: for example **Fin: 116 (top of the tail), 95%**, **Part of the registration: AM (nose gear door)**, **Name: …**, and, if it could tell, **Worked out, not read: C-GNAM: …**.
   - **Expected:** with no registration read surely, a line **Found online: … (page)**, or **Searched the web: nothing found for these markings**, or **The web search failed: …**. Open the page it names: it should tie the registration to the markings.
   - **Expected:** a registration worked out is offered, labelled "(worked out by Claude, not read)", "(AM read on its own fits it)", "(photos named … have it)" or "(found online by Claude)". It is **unticked** unless it is the only answer and its lookup gives the airline and type the photo shows. The airline, type (from Claude, 80%) and **Name …** are offered ticked.
4. Put the fin in the fin table (Settings → Read aircraft → Fin numbers → Import CSV, a line like `Air Canada,116,C-GNAM`) and reopen the photo's review (right-click → **Read aircraft**).
   - **Expected:** the registration is now offered "(from Air Canada fin 116, 95%)", as for a fin read on this computer, without asking Claude again.
5. Tag another photo with the same airline and a registration ending in the characters on the gear door (or with the same name and a registration), then reopen the first photo's review.
   - **Expected:** that registration is offered, labelled as fitting the gear door's characters (or the name). A registration of another airline ending the same way is not offered.
6. Accept with only **Name …** ticked.
   - **Expected:** the photo gets the keyword `Aircraft|Name|…` (it shows in the inspector) and nothing else.
7. Read the same photo again with **Search online** unticked.
   - **Expected:** no **Found online** line. The next time the box opens, Search online is still unticked.
8. Read a photo whose registration Claude reads clearly, with Search online ticked.
   - **Expected:** the registration is read as before, with where it was read ("Registration: C-FJZS (rear fuselage)"), and no web search is made (no Found online line).
9. Check that the photo files are unchanged (same size and modified date).

---


## Read registration with AI: your hint

Same on **Windows** and **macOS**. You need an API key for Claude, ChatGPT or Gemini in **Settings → Tag with AI**. Each Send makes one paid request. Use a photo whose registration Read aircraft could not read, for example one with the registration on the nose gear door or with a second aircraft behind.

1. Right-click the photo → **Read aircraft with Claude** (or another AI with a key).
   - **Expected:** nothing is sent yet. A box titled **Read aircraft with Claude** opens with a text field (empty the first time), "0 of 1,000 characters", and **Cancel** and **Send to Claude**.
2. Press **Cancel** (or Escape).
   - **Expected:** the box closes, no review window opens and nothing is sent.
3. Open it again and type `This is a WestJet 737.`, press **Shift+Enter**, then type `The registration is on the nose gear door.` Press **Enter**.
   - **Expected:** Shift+Enter starts a new line and Enter sends. The review window opens on the photo, and when the answer arrives it shows the AI's line, **Why: …** and under it **Your hint:** with your two lines.
   - **Expected:** the reasoning says whether the hint helped, or that the photo disagreed with it. If you give a wrong hint (for example `This is an Air Canada aircraft` on a WestJet photo), it should still read what is painted and say the photo disagrees.
4. Close the review window, then open the viewer on the same photo and click **Read with AI → Read aircraft with Claude**.
   - **Expected:** the box starts with your last hint, all selected (typing replaces it). Escape closes only the box; the viewer stays open.
5. Open it again, press **Clear**, then **Send to Claude**.
   - **Expected:** the new answer replaces the old one, and the review window shows no **Your hint** line.
6. Paste a very long text (more than 1,000 characters) into the box.
   - **Expected:** it stops at 1,000 characters and says "1,000 characters: the most sent".
7. Close the app and open it again; open the photo's review (right-click → **Read aircraft**).
   - **Expected:** the AI's answer, its reasoning and **Your hint** (if one was sent) are still shown, with no new request. The photo file is unchanged (same size and date).

---





## Read aircraft: a read with only a fin is not dismissed

Same on **Windows** and **macOS**. Use A7_00829.JPG, or another photo whose fin shows but whose registration and airline title are not read. The fin table (Settings → Read aircraft → Fin numbers) must know its fin.

1. Open the review window for that photo (select it, right-click → **Read aircraft**).
   - **Expected:** the photo waits for review (not marked Dismissed) and offers the registration from its fin, ticked when the table has one answer for that date.
2. If the photo was read with 0.13.7, do not read it again: open the review window for it or for its folder.
   - **Expected:** it waits for review again, with the registration from its fin. A photo you dismissed yourself stays dismissed.
3. Take a photo whose read has only a number the fin table does not know (or remove that fin from the table), and open its review.
   - **Expected:** it is set aside as before; tick **Show accepted and dismissed too** to see it as Dismissed.
4. Right-click a folder → **Read aircraft again** on a folder with such photos.
   - **Expected:** photos dismissed only because nothing was read before now wait for review if their fin gives a registration. Photos you accepted or dismissed stay so. The photo files are unchanged.

---

## Read aircraft: small and widely spaced letters

Same on **Windows** and **macOS**. Use photos of an Air Canada aircraft a third of the picture wide or less, for example A7_06124, A7_06125 and A7_06126 of 2021-06-09.

1. Select the three photos, right-click → **Read aircraft again**.
   - **Expected:** A7_06126 offers **C-GIUF** and **Air Canada** (not ANA). A7_06124 and A7_06125 offer C-GIUF too, from fin 455 or from the same shot.
2. Read again a photo whose registration was already read well (for example a KLM or Ethiopian one).
   - **Expected:** the same registration as before, in about the same time.
3. Read again a photo where no registration can be seen.
   - **Expected:** it takes a few seconds longer than before and offers no registration that is not on the aircraft.

---

## Greyed-out menu entries say why

Same on **Windows** and **macOS**.

1. Right-click a **video** in the grid and hover each greyed-out entry: Add route…, Fill in route keywords, Upload to Flickr…, Name and find…, Edit suggestions…, and Read registration with … (if an AI has a key).
   - **Expected:** each tooltip says **Photos only: this is a video**. Read aircraft and Tag with AI are not greyed out.
2. Right-click a **photo** and hover the same entries.
   - **Expected:** they are enabled and their tooltips say what they do. If Find the route online is off in Settings → Read aircraft, Add route… is greyed out and its tooltip says to turn it on there.

---

## Read registration with AI

Same on **Windows** and **macOS**. You need an API key for at least one of Claude, ChatGPT or Gemini in **Settings → Tag with AI**. Each photo sent costs about what one photo of Tag with AI costs with the model chosen there. Pick a photo whose registration Read aircraft could not read (small, far away, at an angle or half hidden). Read aircraft's models do not need to be on.

1. Right-click that one photo in the grid.
   - **Expected:** below Read aircraft there is one entry for each AI that has a key, for example **Read aircraft with Claude**. Hover it: the tooltip says a full-size copy cropped to the aircraft is sent to Claude (with the model from Settings) and that the result waits for your review. An AI with no key has no entry.
2. Select two photos, right-click one of them.
   - **Expected:** the entries are greyed out. Hover one: the tooltip says **One photo only**.
3. Right-click a video.
   - **Expected:** greyed out, tooltip **Photos only: this is a video**.
4. Remove every AI key in Settings → Tag with AI (or try on a computer with none), then right-click a photo.
   - **Expected:** one greyed-out **Read registration with AI**, whose tooltip says to add a key in Settings → Tag with AI. Add your key back.
5. Right-click the hard photo → **Read aircraft with Claude** (or the AI you have).
   - **Expected:** the Read aircraft window opens on that photo with a spinner. Within about 5 to 30 seconds it shows, under the photo, a line such as **Claude read JA02WJ (medium, 80%)**, the model, the airline and type it saw, a **Why:** paragraph saying where on the aircraft it read the registration and which letters were hard, and **Sent: a … crop of the aircraft** (or **the whole photo** if the aircraft finder is not installed or found nothing).
   - The registration is in the list with **(Claude, 80%)** beside it and ticked if it is at or above the window's registration level; with the online lookup on, the lookup's type and airline are offered beside it, as for any read.
6. Before pressing anything, open the inspector for that photo.
   - **Expected:** no new Aircraft keyword yet.
7. Press **Accept**.
   - **Expected:** the ticked keywords (for example `Aircraft|Registration|JA02WJ`) are now on the photo, in the inspector and in By aircraft. The photo file itself is unchanged (same size and modified date).
8. Right-click the same photo → read it with another AI (for example Gemini).
   - **Expected:** the window shows Gemini's answer in place of Claude's, waiting for review again; keywords already accepted stay.
9. Switch to the details view (Ctrl+3; on a Mac, Cmd+3) and right-click a photo's row, then open a photo in the viewer and right-click the picture.
   - **Expected:** both menus have the same Read registration entries. In the details view they are greyed out with **One photo only** when several rows are selected and **Photos only: this is a video** on a video row; in the viewer, greyed out with the video reason on a video. Choosing one opens the review window for that photo, as from the grid.
10. Open a photo in the viewer and press **Read registration** in its toolbar (beside Read aircraft).
    - **Expected:** a small menu lists the same entries (one per AI with a key). Esc closes it and the viewer stays open. Choosing one opens the review window for that photo. Open a video: the Read registration, Name and find, Edit suggestions and Faces buttons are greyed out, and each tooltip says **Photos only: this is a video**.
11. Read the same photo with **Read aircraft** (on this computer).
   - **Expected:** the AI's answer and its Why are still shown after that read.
12. Disconnect the photo's drive (or try a photo whose drive is away) and ask an AI.
    - **Expected:** it is not sent; the window says the full-size picture could not be read and a thumbnail is too small for a registration.
13. Open **Help** and search for "registration".
    - **Expected:** one of the topics is about asking an online AI, with a step for Read aircraft with Claude, ChatGPT or Gemini.

---

## Read aircraft: a fin with no airline read

Same on **Windows** and **macOS**. Use photos whose fin (fleet number) shows but whose airline title does not, for example A7_08170.ARW (2021-07-10, fin 116) and A7_08043.ARW (2021-07-05, fin 114). The fin table (Settings → Read aircraft → Fin numbers) must know those fins.

1. Select A7_08043.ARW (it has the keyword Aircraft|Airline|Air Canada), right-click → **Read aircraft**. No need to read it again if it was read before.
   - **Expected:** the review window offers **C-GMZY**, ticked, with "(from Air Canada fin 114, 99%; airline from its keywords)" beside it.
2. Take a photo with a fin and no airline keyword (remove the airline keyword from a copy of the case above, or use another), and open its review.
   - **Expected:** the registration from the fin table is offered with "(fin …: Air Canada's in your fin table; airline not read)". It is ticked only when the lookup or the national register says the same type as the photo shows (an A220-300 here), otherwise unticked.
3. Accept.
   - **Expected:** the registration is added; nothing else changes. The photo file is unchanged.

---

## A render run that ends on its own

Same on **Windows** and **macOS**. This checks that the background workers stop when there is nothing left to do, even when a thumbnail is asked for late.

1. Add a folder of a few photos in place (Folders screen), then disconnect that drive (or rename the folder) so the photos are away.
2. Queue Read aircraft for those photos in the app (select them, right-click, **Read aircraft**), then close the app.
3. Run `cargo run -p keepsake-cli -- renders run --queued-only` in a terminal (it works through the queue and stops when it is empty).
   - **Expected:** it finishes within a few seconds to a minute and prints its summary. It does not sit there with no output. Photos with a thumbnail are read; the others stay queued, not failed.
4. Run it again a few times.
   - **Expected:** it ends each time.
5. On GitHub, open a CI run of this branch.
   - **Expected:** the Windows job shows a 90-minute limit and the macOS job a 60-minute limit (a hung test fails the job at that point instead of after 6 hours).

---

## Drop photos on the aircraft or face tree

Same on **Windows** and **macOS**.

1. In the sidebar, choose **By aircraft** and open an airline with its arrow (▸) to see its types. In the grid, select three photos (click one, Shift-click another).
2. Press on one of the selected photos and drag it over a type line, for example **Boeing 787-9**.
   - **Expected:** a blue label follows the pointer: **Tag 3 photos: Air Canada › Boeing 787-9**, and that line is outlined. Over a "No type named" line, or a year, the label only says **3 photos** and nothing is outlined.
3. Release on the type line.
   - **Expected:** the three photos now have that airline and type in the inspector's Keywords, and their old airline and type are gone. Their registration and other keywords (route, holidays) are still there. The tree's counts change, and the photos stay selected.
4. Drag one photo onto a **registration** line.
   - **Expected:** it gets that airline, type and registration, replacing its old ones.
5. Start a drag and press **Esc**, or release over the grid.
   - **Expected:** nothing changes. A click on a selected photo, without moving, still selects just that photo.
6. Choose **By face**. Select two photos of someone, then drag them onto another person's name, for example **Sara**.
   - **Expected:** the label says **Tag 2 photos: Sara**. After you release, both photos are under Sara and no longer under the other person. On a photo with one face, opening it shows that face named Sara. On a photo with several faces, the faces that had other names now have none.
7. Open one of those photos' sidecars (the library's `sidecars` folder for a read-only drive).
   - **Expected:** `People|Sara` is in it and the other name is not. The photo itself is unchanged.

---

## Faster keyword edits

The same on **Windows** and **macOS**. Use your real library. On first start it updates the catalog to schema v24, which adds one index and takes a moment.

1. Select one photo. In the inspector, add the keyword `Test|Speed` and press Enter.
   - **Expected:** the chip appears within about a second. Within a second or two the toolbar's tag list (the tag filter) includes **Test|Speed (1)**. Before this fix the tag list took about two minutes to come back, and the app was sluggish meanwhile.
2. Remove the `Test|Speed` chip.
   - **Expected:** it goes just as quickly. `Test|Speed` and `Test` are gone from the toolbar's tag list and from the keyword suggestions.
3. Select about 40 photos (drag a rectangle, or Select mode) and add `Test|Speed` in the inspector.
   - **Expected:** under a second, the network-drive photos too. Their folders were added read-only, so Keepsake keeps their sidecars in the library's `sidecars` folder on this computer. The inspector then shows **Test|Speed** on all of them.
4. Open the sidecar of one of them in a text editor: under the library's `sidecars` folder for a read-only drive (all of yours), or `<photo name>.ARW.xmp` beside the photo for a writable one.
   - **Expected:** `Test|Speed` is in it. The photo itself has the same size and modified date as before.
5. With the same photos still selected, remove `Test|Speed`.
   - **Expected:** it goes from all of them, and from their sidecars.
5a. Add `Test|Some` to three of those photos only, then select all of them again and remove `Test|Some` (its chip reads "3 of …").
   - **Expected:** it is quick. Only those three photos' sidecars change: their modified time moves, and the others' stays the same.
6. Select more than 50 photos (for example, a whole day) and add, then remove, a keyword.
   - **Expected:** it runs in the background with progress in the status bar, and you can keep browsing while it does.

---

## Read aircraft: a US registration with a letter read for a digit

Same on **Windows** and **macOS**. The network drive with the 2020 photos must be connected, so they are read at full size.

1. Right-click the day 2020-04-02 (or the folder of A7_04866.ARW) → **Read aircraft again**, then open the review window.
   - **Expected:** A7_04866, A7_04867 and A7_04868.ARW each offer **N319FE** beside FedEx. Before, none offered a registration.
2. Read aircraft again on other US aircraft (2022-03-12 has American's N809AW).
   - **Expected:** the same registration as before.
3. Read aircraft again on a photo with no aircraft text, or with signs and words starting with N.
   - **Expected:** no new registration is offered.

---

## Read aircraft: Chinese registrations with a letter between digits

Same on **Windows** and **macOS**.

1. Right-click the day 2020-11-27 (or the folder of A7_09829.ARW) → **Read aircraft again**, then open the review window.
   - **Expected:** A7_09829.ARW offers **B-20C6** beside China Southern and Boeing 787-9. Before, it offered no registration.
2. Read aircraft again on other Chinese aircraft, with all-digit marks (B-2447) or letters at the end (B-32DN).
   - **Expected:** the same registration as before.
3. Read aircraft again on a Hong Kong (B-HNR), Taiwan (B-18901) or other photo read before (C-FJZS, D-ABYI, N901NN).
   - **Expected:** the same registration as before.

---

## The macOS DMG

**macOS** (Apple Silicon), macOS 14 or later. **Windows:** the release still has the same four Windows installers.

1. From the next release (or a dry run: Actions → Release → Run workflow, then the **installer-macos-arm64-dmg** artifact), download `Keepsake_X.Y.Z_aarch64.dmg` and open it.
   - **Expected:** a window with Keepsake and an Applications shortcut.
2. Drag Keepsake to Applications, eject the DMG, and open Keepsake from Applications.
   - **Expected:** macOS says it cannot check Keepsake for malicious software (it is not notarized yet). It does not say the app is damaged.
3. Open System Settings → Privacy & Security, click **Open Anyway** for Keepsake, and confirm.
   - **Expected:** Keepsake opens. From then on it opens normally.
4. Follow "The Mac app with its helpers" below from step 3 (thumbnails, RAW, video, metadata, diagnostic report, AI, About).
5. In Terminal, run `/Applications/Keepsake.app/Contents/MacOS/keepsake-app --self-check`.
   - **Expected:** JSON with `"ok": true`, and every tool's path inside `/Applications/Keepsake.app/Contents/Resources`.

---

## The Mac app with its helpers

**macOS** (Apple Silicon), macOS 14 or later. **Windows:** nothing changes.

1. On GitHub → Actions → CI, open the latest run on this branch, and download the **keepsake-macos-app** artifact. Unzip it.
2. In Terminal, run `xattr -dr com.apple.quarantine ~/Downloads/Keepsake.app`, then open `Keepsake.app`. It is not signed yet.
   - **Expected:** Keepsake opens; no "cannot be opened" dialog after clearing the quarantine flag.
3. Add a folder with a few JPEGs, a RAW (ARW) and a Sony MP4.
   - **Expected:** thumbnails for all three; the RAW opens full size in the viewer (dcraw_emu); the MP4 plays (proxy made by FFmpeg with VideoToolbox); the inspector shows metadata (ExifTool).
4. Open Help → Get help → **Copy diagnostic report**, and paste it into a text editor.
   - **Expected:** ffprobe, ffmpeg, ExifTool and dcraw emulator are found under `Keepsake.app/Contents/Resources`.
5. Turn on on-device AI and tag a few photos.
   - **Expected:** tags appear (ONNX Runtime loads from the app).
6. Open Tools → About.
   - **Expected:** the third-party notices list FFmpeg, LibRaw and ONNX Runtime.

---

## FFmpeg for macOS

**macOS** (Apple Silicon) only. **Windows:** nothing changes; `scripts\setup.ps1` still installs BtbN's build.

1. In Terminal, in the repository, run `scripts/setup.sh`.
   - **Expected:** "Downloading ffmpeg-9.0.2-macos-arm64-lgpl.zip", "✓ SHA-256 OK", "Installed …/vendor/ffmpeg and …/vendor/ffprobe", "✓ Licence verified: LGPLv2.1", and "ffprobe version 9.0.2". No warning that FFmpeg is not configured.
2. Run `scripts/setup.sh` again.
   - **Expected:** "FFmpeg/ffprobe already present." and the same licence line; nothing is downloaded.
3. Run `vendor/ffmpeg -hide_banner -encoders | grep videotoolbox`.
   - **Expected:** `h264_videotoolbox` and `hevc_videotoolbox` are listed.
4. Run `vendor/ffmpeg -hide_banner -f lavfi -i testsrc2=size=1280x720:rate=25 -t 3 -c:v h264_videotoolbox -b:v 4M -y /tmp/vt.mp4`, then `vendor/ffprobe -hide_banner /tmp/vt.mp4`.
   - **Expected:** no error and no "cannot be opened" dialog; ffprobe shows a 3-second h264 1280×720 video.
5. Run `otool -L vendor/ffmpeg`.
   - **Expected:** only paths under `/usr/lib` and `/System/Library`.

---

## Upgrading the Windows installer

**Windows** only (macOS has no NSIS installer, nothing to test). Use a build made from this branch, numbered above the installed one.

1. With an older Keepsake installed, and **Keepsake open**, run the new `Keepsake_<version>_x64-setup.exe`.
   - **Expected:** no "Already Installed" page and no uninstaller. It goes straight to installing, closes Keepsake (asking first if needed) and finishes. No "Error launching installer", no "Unable to uninstall".
2. Repeat from 0.11.7 or earlier (the old publisher, the case that first failed).
   - **Expected:** the same, and it installs into the old folder (`%LOCALAPPDATA%\Keepsake`).
3. Open Settings → Apps → Installed apps.
   - **Expected:** one Keepsake, at the new version, publisher Ahmad Elkays.
4. Open Keepsake.
   - **Expected:** the same library, thumbnails and AI models as before; Settings shows the new version.
5. Run the same installer again.
   - **Expected:** the "Already Installed" page appears (same version); Add/Reinstall installs over the top without errors.

---

## Copyright and licence

Same on **Windows** and **macOS**, after installing a build made from this branch.

1. Open **Tools → About**.
   - **Expected:** under the version, "Copyright © 2026 Ahmad Elkays. The source code is available under the Functional Source License 1.1 (FSL-1.1-ALv2)…".
2. **Windows:** in File Explorer, right-click `keepsake-app.exe` in the install folder → Properties → Details.
   - **Expected:** Copyright reads "Copyright © 2026 Ahmad Elkays".
3. **Windows:** open Settings → Apps → Installed apps and find Keepsake.
   - **Expected:** the publisher is Ahmad Elkays.
4. On GitHub, open the repository's main page.
   - **Expected:** GitHub shows the licence as FSL-1.1-ALv2, or "View license", from `LICENSE.md`.

---

## Help and the version in Settings

Same on **Windows** and **macOS**.

Automated (run these first):

```
cd app/ui; pnpm exec vitest run src/unit/help.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/help.spec.ts
```

1. Look at the sidebar's **Tools** list.
   - **Expected:** Folders, Duplicates, Backup, Report, Settings, **Help**, About, in that order.
2. Click **Settings**.
   - **Expected:** under the Settings heading, `Keepsake 0.11.6` (the version you installed).
3. Click **Help**.
   - **Expected:** three cards: **How to** (a list of topics, each closed), **Keyboard shortcuts**, **Get help** (the same version as in Settings).
4. Click **Import a camera card**.
   - **Expected:** it opens to numbered steps; click it again to close it.
5. Type `time` in Find.
   - **Expected:** only the topics that mention time are left, opened; **Fix the time on photos…** names Ctrl+T. Type `zzz`: "No topic matches" appears. Clear Find: every topic is back, closed.
6. In **Keyboard shortcuts**, check a few: Ctrl+F (search), Ctrl+I (inspector), 1 to 5 (stars).
   - **Expected:** each does what the table says. **macOS:** a note says to use ⌘ where it says Ctrl.
7. Click **Copy diagnostic report** in Get help, then paste into Notepad (TextEdit on macOS).
   - **Expected:** "Copied to the clipboard."; the paste starts with "Keepsake diagnostic report".

---

## The sidebar tree by face

Same on **Windows** and **macOS**. You need **Recognise faces** on (Settings → On-device AI), some photos searched for faces, at least one person named with right-click → **Name and find…** (a few faces confirmed), and some faces left without a name.

Automated (run these first; they need no faces):

```
cargo test -p keepsake-core --test report_tests face_tree
cd app/ui; pnpm exec vitest run src/unit/nameTree.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/face-tree.spec.ts
```

1. In the sidebar, above the tree, look at the buttons.
   - **Expected:** four buttons, two by two: **By date**, **By folder**, **By aircraft**, **By face**, each label on one line.
2. Click **By face**.
   - **Expected:** the people you named, **A to Z**, each with a photo count; **Unnamed faces** last.
3. Click a person.
   - **Expected:** the library shows that person's photos; the heading is their name; the count under the grid equals the number beside the name. The node opens to its years, newest first (**No date** last, if some of their photos have no date).
4. Click a year, then open it and click a month.
   - **Expected:** heading `Sara › 2019`, then `Sara › 2019 › June`; each time the item count equals the node's number.
5. Click **Unnamed faces**.
   - **Expected:** the photos with at least one face that has no name yet, including faces only suggested in Name and find and not confirmed. A photo with a named person and an unnamed face also shows here. Photos where you marked the only face **Not a face** do not.
6. Name one of those faces (right-click the photo → **Name and find…**, or in the viewer with **Faces**), then wait a moment.
   - **Expected:** the person's count goes up; if that was the photo's only unnamed face, **Unnamed faces** goes down by one.
7. Click **By date**, then **By face** again; then close and reopen Keepsake.
   - **Expected:** By face comes back, with the same nodes open and scrolled as you left them.
8. In a library with face recognition never used (or after **Delete all face data**), click **By face**.
   - **Expected:** a short note says no face is found or named yet and how to start (Recognise faces, then Name and find).

---

## The sidebar tree by aircraft

Same on **Windows** and **macOS**. You need some photos with aircraft keywords (accepted in Read aircraft, or typed, such as `Aircraft|Airline|KLM`), ideally a few with a type or registration but no airline.

Automated:
```
cargo test -p keepsake-core --test report_tests aircraft_tree
cd app/ui; pnpm exec vitest run src/unit/nameTree.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft-tree.spec.ts
```

1. In the sidebar, above the tree, click **By aircraft**.
   - **Expected:** the tree lists the airlines **A to Z**, each with its photo count; **No airline named** is last. There is no second row of buttons. The Calendar tree is gone.
2. Open Tools → Report → Aircraft (drill-down) and compare.
   - **Expected:** the same airlines with the same counts (the report lists them by photos, the sidebar A to Z).
3. Click an airline (KLM, say).
   - **Expected:** the library shows its photos; the heading reads "KLM" and the item count is the number beside KLM. The line opens to its **types**, A to Z, with **No type named** last.
4. Click a type, then one of its **registrations**.
   - **Expected:** the heading reads "KLM › Boeing 747", then "KLM › Boeing 747 › PH-BFA"; each time the item count equals the line's number.
5. The registration opens to its **years**, newest first, **No date** last if some photos have no date. Click a year, then open it and click a **month**.
   - **Expected:** the years' numbers add up to the registration's; the heading reads "KLM › Boeing 747 › PH-BFA › 2019", then "… › 2019 › June"; each time the item count equals the line's number.
6. Click a **No type named** (or No registration named) line.
   - **Expected:** the photos of the lines above it that name no type (no registration).
7. Close and start Keepsake again.
   - **Expected:** the sidebar still shows By aircraft, with the same lines open. **By date** brings the calendar back.
8. Accept a new registration in Read aircraft (or add an `Aircraft|Registration|…` keyword to a photo).
   - **Expected:** within a few seconds it is in the tree under its airline and type, with its count.
9. With the keyboard: Tab into the tree, use ↓ ↑ to move, → to open a line, ← to close or go up, Enter to show.
   - **Expected:** works as in the date tree.

---

## Read aircraft: the flag after a Canadian registration

Same on **Windows** and **macOS**.

1. Right-click the day 2024-05-18 (or the folder of A7_08885.ARW) → **Read aircraft again**, then open the review window.
   - **Expected:** A7_08885.ARW offers **C-GZQX** beside Porter Airlines and "Fin 929". Before, it offered no registration.
2. Read aircraft again on other Porter photos (2025-01-12 has _DSC0855.ARW).
   - **Expected:** the registration painted after the back door is offered, without the flag's letters (C-GZOB… not C-GZOBM).
3. An Air Canada photo read before, read again.
   - **Expected:** the same registration as before.

---

## Aircraft report: lines with no airline open

Same on **Windows** and **macOS**. You need some aircraft photos tagged with a type or registration but no airline.

1. Tools → Report → Aircraft. The drill-down shows **No airline named** (in grey) among the airlines.
   - **Expected:** its name is a link; clicking it opens the photos with aircraft keywords but no airline keyword. The heading reads "No airline named".
2. Back to the report. Open **No airline named**, click one of its types.
   - **Expected:** the photos of that type that name no airline. A photo of that type that does name an airline is not among them.
3. Open the type, click a registration under it.
   - **Expected:** the photos with that type and registration and no airline; the heading reads "No airline named › <type> › <registration>".
4. Under a named airline, click **No type named**.
   - **Expected:** that airline's photos with no type keyword; the count matches the line's number.

---

## Read aircraft again for a folder or dates

Automated:
```
cargo test -p keepsake-core --test aircraft_tests a_folder_read_again_keeps_its_reviews_and_learns_its_fins
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts -g "again"
```

Manual (both OSes; Read aircraft on; a folder whose aircraft photos were read before this build, some accepted with their registration and airline, some dismissed, some waiting):
1. Right-click the folder → **Read aircraft**.
   - **Expected:** nothing is read again (already read).
2. Right-click it → **Read aircraft again**.
   - **Expected:** the window reads every aircraft photo of the folder (the count goes up to all of them). Photos accepted or dismissed before do **not** come back to the list. Waiting ones are listed as before.
3. Settings → Read aircraft → **Fin numbers** → Show.
   - **Expected:** the fins of the accepted, tagged photos whose tail number was read are there ("Learned from N photos"), without pressing Learn from tagged photos.
4. In the review window, a waiting photo of the same aircraft where only the airline and fin were read.
   - **Expected:** it offers the registration "(from … fin …)".
5. Right-click a year (or month, day) in the calendar → **Read aircraft again**.
   - **Expected:** the same, for those dates.
6. Pick one accepted photo, right-click → **Read aircraft**.
   - **Expected:** it is read again and waits for review (as before).
7. Keywords on every photo are unchanged; originals untouched.

## Read aircraft: a registration offered from the fin (part 3)

Automated:
```
cargo test -p keepsake-core --lib fins::tests::the_registration_for_a_photo_s_time_is_picked
cargo test -p keepsake-core --test aircraft_tests a_photo_with_its_airline_and_fin_read_is_offered_the_registration
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts
```

Manual (both OSes; Read aircraft on, **Look registrations up online** on; the fin table has Air Canada 147 → C-GJYI, learned in part 2's steps or imported):
1. Pick A7_08117, A7_08118 and A7_08120 (the registration is not read on them, the tail's fin is). Select them, right-click → **Read aircraft** (selected photos are read again; a folder's Read aircraft skips photos already read).
   - **Expected:** each offers **Registration C-GJYI** ticked, labelled "(from Air Canada fin 147, NN%)", with the type and airline adsbdb gives. "Fin 147" also shows under also read.
2. Import a second row for the same fin at the same time (`Air Canada,147,C-FAAA,2020`), then Read again one of them.
   - **Expected:** no registration from the fin (two at once). Remove that row afterwards.
3. A photo of a different aircraft type whose fin number happens to be in the table for that airline.
   - **Expected:** the registration is offered unticked when adsbdb's type is not what the photo shows.
4. A photo where the registration itself is read.
   - **Expected:** offered as read, with no "(from … fin …)" label.
5. Accept a photo offered from its fin.
   - **Expected:** it gets the registration, airline and type keywords. Originals untouched.

## Read aircraft: the fin table (part 2)

Automated:
```
cargo test -p keepsake-core --lib ai::aircraft::fins
cargo test -p keepsake-core --test aircraft_tests fin_table
cd app/ui; pnpm exec vitest run src/unit/aircraftFins.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts -g "Fin numbers"
```

Manual (both OSes; Read aircraft on). **This build moves the catalog to schema v23: an older Keepsake cannot open the library afterwards.** Make a backup first if you may go back.
1. Settings → Read aircraft → **Fin numbers**.
   - **Expected:** "No fins yet." with **Learn from tagged photos** and **Import CSV…**.
2. Pick A7_08117 to A7_08120 (Air Canada A220, C-GJYI) and photos of other tagged aircraft whose tail number shows. Right-click → **Read again**, wait, then close the review window without accepting. Back in Settings, click **Learn from tagged photos**.
   - **Expected:** "N photos gave a fin." for the tagged photos whose fin was read surely; the count line says how many fins for how many airlines. **Show** lists Air Canada, the fin, C-GJYI, the photo dates, "Learned from N photos". Click it again: the counts do not grow.
3. Read a new photo of an aircraft with its fin and registration both readable; accept it in the review window.
   - **Expected:** its fin appears in the table (or its dates and photo count grow).
4. Make a CSV file, for example:
   ```
   Airline,Fin,Registration,From,To
   Air Canada,401,C-FPWD
   Nowhere Air,12,C-FAAA
   Air Canada,147,C-GHKR,2026
   ```
   Click **Import CSV…** and choose it.
   - **Expected:** "2 added, 0 updated. 1 line not kept: line 3: Nowhere Air is not an airline Keepsake knows". In the table C-FPWD shows "any time", Imported. C-GHKR shows "from 2026-01-01". C-GJYI and C-GHKR are not marked "(two at once)" unless their dates overlap. Import the same file again: "0 added, 2 updated."
5. **Export to CSV…**, save, and open the file in a spreadsheet.
   - **Expected:** Airline, Fin, Registration, From, To, Source, Seen columns, one row per table row.
6. **Remove** a row.
   - **Expected:** it is gone from the table and stays gone after reopening Settings.
7. Photos and their keywords.
   - **Expected:** nothing on any photo changed; originals untouched.

## Read aircraft: fin numbers read (part 1)

Automated:
```
cargo test -p keepsake-core --lib marks::tests::a_number_alone_is_a_fin
cargo test -p keepsake-core --lib marks::tests::fins_are_kept_beside_the_marks
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts
```

Manual (both OSes; Read aircraft on):
1. Pick photos of an Air Canada or US airline aircraft whose tail number is visible (for example A7_08117 to A7_08120). Right-click → **Read again**, then open the review window.
   - **Expected:** under **Also read**, "Fin 147" (the number on the tail, with its confidence) beside the airline. No keyword "147" is offered or added.
2. A photo with a number but no airline read (a gate or a stand number, a plane with no titles).
   - **Expected:** no "Fin …" line.
3. A photo read before this build (not read again).
   - **Expected:** opens as before, with no fins and no error.
4. Accept a photo with a fin shown.
   - **Expected:** only the registration, airline and type keywords are added, as before. (Learning the fin comes in part 2.)

## Read aircraft: a big aircraft in a large photo is also read cut out

Automatic:
```
cargo test -p keepsake-core --lib a_big_aircraft_in_a_shrunk_picture
cargo test -p keepsake-core --lib only_the_text_on_the_aircraft_found_is_read
```

Manual (both OSes; Read aircraft on):
1. A photo where the aircraft fills most of the frame and its registration is small (A7_08119.ARW of 2024-05-05: C-GJYI beside the flag). Right-click → **Read again**.
   - **Expected:** the registration is offered (C-GJYI), with the type as before. Reading takes a few seconds longer than before.
2. Open the review window on a neighbouring photo of the same burst (A7_08117, 08118 or 08120).
   - **Expected:** "The same shot" offers C-GJYI from A7_08119, though those photos did not read it themselves.
3. A photo whose aircraft is small in the frame, and one taken with a small camera picture (under about 3200 px wide).
   - **Expected:** read as before; nothing new or missing.

---

## Read aircraft: a burst is one shot, and a registration one letter off

Automatic:
```
cargo test -p keepsake-core --lib near::
cargo test -p keepsake-core --lib a_shot_follows_a_burst
cargo test -p keepsake-core --test aircraft_tests one_letter_off
cargo test -p keepsake-core --test aircraft_tests a_burst_is_one_shot
cargo test -p keepsake-core --test aircraft_tests flightradar24_is_asked_about_a_mark
```

Manual (both OSes; Read aircraft on, with **Look registrations up online** on; a Flightradar24 token saved and **Look up a new registration on its own when it is tagged on a photo** on):
1. Pick A7405080 to A7405082 (or any photos where a registration was read one letter off). Right-click → **Read again**. Wait for reading to finish (a few seconds more: adsbdb is asked about the marks one letter off).
   - **Expected:** adsbdb knows none of them, so within about a minute Flightradar24 is asked (Settings → Flightradar24 shows it running; about 2 credits). Close and open the review window: the photo offers **Registration JA02WJ** ticked, labelled "(read JA02NJ 95%; Flightradar24 knows JA02WJ)", with Type Airbus A350-1000 and the airline, and JA02NJ beside it unticked "(95%, as read)".
   - **Also:** where adsbdb knows the right one (a C- or N- registration read one letter off), the label says "adsbdb knows …" at once, with no Flightradar24 question.
2. In the same photo, look at **The same shot**.
   - **Expected:** every photo of the burst is listed (A7405080 to A7405100, not only those within 10 s), the alike ones ticked; a line says "Registration read on 3 of 21 photos (JA02NJ) of this shot."
3. Click **Accept (and 20 more)**.
   - **Expected:** all 21 photos get Aircraft|Registration|JA02WJ (and the airline and type ticked); none gets JA02NJ. A photo taken minutes later (A7405101) gets nothing.
4. Move the same-shot slider down to 2 s.
   - **Expected:** the shot stops at the first gap longer than 2 s.
5. A photo whose registration adsbdb knows (for example a C- or N- registration read right).
   - **Expected:** offered as read, nothing asked about one letter off, no "knows" label.

## Read aircraft: registrations missing a letter, and O for zero in JA marks

Automatic:
```
cargo test -p keepsake-core --lib unsure_lines_are_read_again
cargo test -p keepsake-core --lib a_box_is_lengthened
cargo test -p keepsake-core --lib registrations_are_recognised
```

Manual (both OSes; Read aircraft turned on and its models installed):
1. Pick a photo of a plane high overhead with its registration under the wing, small in the frame (letters well under 50 px high). Right-click → **Read aircraft** (or **Read again**).
   - **Expected:** a registration is offered where before there was none, or the right one where before a letter was missing. Very small letters can still come out one letter wrong (on A7405081, JA02WJ comes out JA02NJ): check it against the photo before accepting.
2. A photo with a clear registration on the side that came out a letter short, or not at all (A7_07933.ARW of 2024-05-04: C-GFCH). Right-click → **Read again**.
   - **Expected:** the full registration is offered (C-GFCH), with the airline as before.
3. A photo whose Japanese registration has a zero after JA (JA01XJ, JA02WJ, JA08AN).
   - **Expected:** if the zero is read as the letter O, it is still offered with a zero (`JA02…`, not `JAO2…`).
4. A close-up photo with big registration letters read before, and one with a big airline title.
   - **Expected:** the same as before this change; nothing new or changed.

---

## Add route chooses OpenSky or Flightradar24 by the photo's date

Automatic:
```
cargo test -p keepsake-core --lib the_source_is_chosen
cargo test -p keepsake-core --lib flightradar24_s_refusal
cargo test -p keepsake-core --test aircraft_tests automatic
cargo test -p keepsake-core --test aircraft_tests flightradar24_s_plan
```

Manual (both OSes; Find the route online on; OpenSky client and Flightradar24 token saved):
1. Settings → Read aircraft → **Flights from**. Choose **Automatic** (a settings file from before says OpenSky: change it once).
   - **Expected:** "Photos from the last 30 days go to Flightradar24 … older ones to OpenSky."
2. Select photos from this week and photos from last year; right-click → **Add route…**.
   - **Expected:** this week's photos say "Flights from Flightradar24", last year's "Flights from OpenSky"; each gets its flight (or "no flight near").
3. A photo 20 days old (with a plan shorter than 30 days, such as the owner's 30-day plan near its edge, or a 7-day one).
   - **Expected:** if Flightradar24 refuses it as before the plan, the photo is answered by OpenSky (not failed); Settings now says the plan's real number of days, and it stays after restarting the app.
4. Remove the Flightradar24 token. Add route on this week's photos.
   - **Expected:** OpenSky is asked (today's flights appear in OpenSky from tomorrow).
5. Remove the OpenSky client instead, token saved. Add route on last year's photos.
   - **Expected:** "older than your Flightradar24 plan's N days: add an OpenSky client ID and secret …".
6. Choose **OpenSky only**, then **Flightradar24 only**; Ask again on a photo.
   - **Expected:** only that service is asked; a photo answered before keeps its answer until Ask again.

## Add route: one OpenSky question per aircraft

Automated:
```
cargo test -p keepsake-core --test aircraft_tests opensky_request
cargo test -p keepsake-core --test aircraft_tests aircraft_make
cargo test -p keepsake-core --lib days_are_asked
```

Manual (both OSes; Find the route online on, OpenSky client saved, Flights from: OpenSky):
1. Pick 20 or more photos of **one** aircraft taken within a few hours (one with an accepted registration), on a day not asked about before; right-click → **Add route**.
   - **Expected:** every photo gets its flight (or "no flight near"); the log shows **one** line "Add route asked OpenSky" for that transponder code (days=1), not one per photo.
2. Photos of that aircraft from 22:00 to 02:00 UTC (both sides of midnight).
   - **Expected:** two log lines (one per UTC day, days=1 each), not one per photo; each photo still offered its own flight.
3. Photos of **two** aircraft in one selection.
   - **Expected:** two questions, one per transponder code.
4. Photos of one aircraft on three days in a row and a week later.
   - **Expected:** four questions, one per day.
5. At OpenSky's limit (or with no credits left): the window says when it goes on; later every photo is answered, the questions not repeated.

## Add route typed by hand: routes from photos already tagged

Automated:
```
cargo test -p keepsake-core --test aircraft_tests typed_flight_number
cd app/ui; pnpm exec vitest run src/unit/aircraftRoute.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts -g "typed by hand"
```

Manual (both OSes):
1. Tag two or three photos `Aircraft|Flight|AC856`, `Aircraft|From|YYZ`, `Aircraft|To|LHR`, and one `Aircraft|Flight|AC856`, `Aircraft|From|YVR`, `Aircraft|To|LHR`.
2. Right-click another aircraft photo → **Add route**; open **Type the flight number** and type `ac 856`.
   - **Expected:** two buttons: "YYZ (Canada) → LHR (United Kingdom): 3 photos, latest …" first, then the YVR one. Nothing is added yet (the inspector shows no new keyword).
3. Click the first button.
   - **Expected:** "Added: From YYZ, From country Canada, To LHR, To country United Kingdom, Flight AC856"; the inspector shows them; the photo file is unchanged (only the sidecar).
4. On another photo type `ACA856`.
   - **Expected:** the same suggestions (the callsign is the same flight).
5. Type a flight no photo has (`XX1`).
   - **Expected:** "No other photo has the flight XX1 with its airports." and **Add only Flight XX1**, which adds only that keyword and keeps any From/To the photo has.

---

## HTTPS through an antivirus or a company proxy

Automated:
```
cargo test -p keepsake-core --lib https_trusts
cargo test -p keepsake-core --lib -- --ignored https_reaches   # needs the internet
```

Manual:
1. **Windows** with an antivirus that scans HTTPS (Avast: Web Shield with HTTPS scanning on). Pick a photo with an accepted registration and right-click → **Add route**. **Expected:** it reaches OpenSky (a route, or "no flight near this time"), not "invalid peer certificate: UnknownIssuer".
2. Also try a registration look-up (Read aircraft with Look up online on) and, if set up, Test the sign-in in Settings → Flickr. **Expected:** both work.
3. **macOS:** the same steps; with no inspecting proxy they work as before.
4. Turn Wi-Fi off and try again. **Expected:** a clear "could not reach" message, as before.

---

## Tools → About: credits and licences

Automated (run here and in CI):
```
cargo test -p keepsake-app --lib about
cd app/ui; pnpm exec vitest run src/unit/licences.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/about.spec.ts
```

Manual (both OSes):
1. In the sidebar, Tools → **About**. **Expected:** "About Keepsake" with the version (0.8.0 or later).
2. **Data and services** lists Flickr (with "This product uses the Flickr API but is not endorsed or certified by SmugMug, Inc."), OpenSky Network, Transport Canada's register (Open Government Licence – Canada), the FAA database, OurAirports, adsbdb and Flightradar24. Click **Open its page** beside Flickr. **Expected:** the browser opens Flickr's API page.
3. **Licences** → Programs shipped beside Keepsake: FFmpeg, ExifTool, LibRaw, ONNX Runtime and DirectML with their licences.
4. **Built into Keepsake (N packages)**: about 370 rows, each with its version, licence and "Rust" or "JavaScript". Type `react` in Find. **Expected:** only react's rows. Type `gpl`. **Expected:** "Nothing matches “gpl”." (no GPL code is built in).
5. Clear Find, find `ts-rs`, click **Show licence**. **Expected:** "The package carries no licence file; this is the standard text of its licence." and an MIT text naming "the authors of ts-rs", then its source address. **Hide licence** closes it.
6. Works the same with Wi-Fi off: nothing on the page is fetched from the internet.

---

## Third-party notices in the installer

Automated (run here and in CI):
```
python scripts/make-notices.py --check
```

Manual:
1. **Windows:** install Keepsake from the setup program. Open the install folder (usually `C:\Program Files\Keepsake`) and then `licenses`. **Expected:** `THIRD-PARTY-NOTICES.txt` is there beside `FFmpeg-LICENSE.txt`, `onnxruntime-LICENSE.txt` and `DirectML-LICENSE.txt`.
2. Open it. **Expected:** it starts "THIRD-PARTY NOTICES FOR KEEPSAKE", then lists the programs shipped beside Keepsake (FFmpeg, ExifTool, LibRaw, ONNX Runtime, DirectML), the Rust crates (about 364) and the JavaScript packages (9), each with its licence and a reference such as `[1a2b3c4d5e6f]` to the licence text further down.
3. Search for `ts-rs 12`. **Expected:** "standard text of its licence; the package carries no licence file", and its reference leads to an MIT text naming "the authors of ts-rs".
4. **macOS** (when the macOS build is made): right-click Keepsake.app → Show Package Contents → `Contents/Resources/licenses/THIRD-PARTY-NOTICES.txt`. **Expected:** the same file.
5. **Developers:** change a dependency in `Cargo.toml` and run `python scripts/make-notices.py --check`. **Expected:** "THIRD-PARTY-NOTICES.txt is out of date". Run it without `--check` and the file is written again.

---

## Upload to Flickr

Automated: `cargo test -p keepsake-core --test flickr_tests` and `cargo test -p keepsake-core --lib flickr`; UI: `pnpm test` (flickr.test.ts) and `pnpm test:e2e -- flickr`.

**Before the first run of this build, back up the catalog.** This build adds catalog tables (migration 0022), and Keepsake does not back up the catalog before migrating it. Close Keepsake and copy your library's `catalog.db` to `catalog.pre-0022.db` beside it (Windows and macOS alike).

You need your own Flickr API key. On flickr.com, go to **The App Garden** → **Create an App** → **Apply for a Non-Commercial Key**. Give it any name (for example "Keepsake, my photos") and copy the **Key** and the **Secret**.

Manual (both OSes):
1. Settings → **Flickr**. Paste the key and the secret, then **Save key**.
   - **Expected:** "The API key is saved. Sign in to Flickr next." Both boxes are empty again, and the key is never shown again.
   - Windows: Credential Manager → Windows Credentials lists `flickr-api-key@Keepsake` and `flickr-api-secret@Keepsake`. macOS: Keychain Access lists them under `Keepsake`.
2. **Sign in to Flickr…**
   - **Expected:** your browser opens Flickr's "Keepsake wants to…" page, and the card shows the page's address in case the browser did not open.
3. On Flickr, choose **OK, I'll authorize it**. Type the code Flickr shows (`123-456-789`) into Keepsake, then **Finish signing in**.
   - **Expected:** "Signed in as <your Flickr name>." A wrong code gives an explained error instead.
4. **Test the sign-in.**
   - **Expected:** "Flickr says you are signed in as <your name>."
5. In the library, right-click one JPEG photo that has keywords such as `Aircraft|Registration|C-FEJC` → **Upload to Flickr…**
   - **Expected:** the window says "To the Flickr account of <you>". **Private** is selected. The photo is ticked, and its tags show `C-FEJC` plus the camera (`Sony`, `Sony ILCE-…`) and the lens.
6. Tick **Machine tags too**.
   - **Expected:** `aircraft:registration=C-FEJC` is added to the tags. Tick **Parent keywords too** and `Aircraft` and `Registration` are added too.
7. Remove a tag (×), add `Test upload` in the photo's box, and leave **Private** selected. **Upload 1 photo.**
   - **Expected:** "Uploading… 0 of 1 done", then "Done: 1 of 1 uploaded." with **Open on Flickr**. On Flickr the photo is private (only you see it) and has exactly the tags shown in the window. Its original file on disk is unchanged (same size and modified time).
8. Right-click the same photo → **Upload to Flickr…** again.
   - **Expected:** "On Flickr already (private, <today>): open it. Tick it to upload it again." The photo is not ticked, and **Upload** is disabled.
9. Select three photos, one of them a RAW (.ARW) file. Choose **Public**, type `Spotting` in **Tags for every ticked photo** and choose **Add to all**, then **Upload 3 photos**.
   - **Expected:** each photo shows its own progress. The RAW goes up as a full-size JPEG, `DSC0xxxx.jpg`. All three are public on Flickr with `Spotting`.
10. Try a choice of **Friends and family**.
    - **Expected:** on Flickr the photo is visible to friends and family only.
11. Unplug the network, then upload a photo.
    - **Expected:** "Trying again shortly: …". When the network is back, it uploads by itself.
12. While several uploads are waiting, choose **Stop**.
    - **Expected:** those not started say "Stopped."; the one under way finishes.
13. A video in the selection.
    - **Expected:** "Videos are not uploaded to Flickr." It cannot be ticked. **Upload to Flickr…** is greyed out when you right-click a video.
14. **Sign out**, then right-click a photo → Upload to Flickr….
    - **Expected:** "Sign in to Flickr in Settings → Flickr first." with **Open Settings**; **Upload** is disabled.
15. **Remove key.**
    - **Expected:** "No API key is saved yet." The Credential Manager / Keychain entries are gone.
16. Sign in again (steps 1–3), then Tools → Report → **Flickr**.
    - **Expected:** "Reading <you> from Flickr… N of M photos", then "N photos on the Flickr account of <you>, by upload date (read from Flickr at HH:MM)". N matches the photo count on your Flickr photostream, including photos uploaded without Keepsake.
    - The tree shows years, newest first, each with its count. The newest year, its newest month and that month's newest day are open. The day shows Flickr's thumbnails, and photos uploaded with Keepsake have a small blue **K**.
    - Hovering a thumbnail shows its title, who can see it and when it was uploaded. Clicking it opens its Flickr page in the browser.
    - Open an older year, then a month, then a day: that day's thumbnails show. The days are your computer's local dates.
17. Leave the report and come back.
    - **Expected:** the tree shows at once and is not read again. Upload a photo with Keepsake, then choose **Refresh from Flickr**: today's count goes up by one, and the new photo has a **K**. Quit and restart Keepsake, then open the report: it is read from Flickr again (nothing is kept in the catalog).
18. Search the log folder (Settings → **Open log folder**) for your key, secret or token.
    - **Expected:** not found.

---

## Fill in route keywords

Automated: `cargo test -p keepsake-core --test aircraft_tests fill_in_route_keywords`

Manual (both OSes; Look registrations up online on):
1. Add the keyword `Aircraft|Flight|AT210` to A7402578.ARW; right-click it → **Fill in route keywords**.
   - **Expected:** the window says "Added: From CMN, From country Morocco, To YYZ, To country Canada"; the inspector shows them.
2. A photo with `Aircraft|From|YYZ` only, whose day Add route found → Fill in route keywords.
   - **Expected:** the flight number and countries added from the flight found.
3. A7402561_1.jpg (From CMN, To YYZ, no flight number) → Fill in route keywords.
   - **Expected:** "Added: Flight AT210" (RAM211 left YYZ that day; RAM210 flies CMN → YYZ).
4. A7402749.ARW (C-FEJC, From YYZ, To IND) → Fill in route keywords.
   - **Expected:** "QK893 and QK895 fly YYZ → IND: choose the one photographed" with **Tag QK893** and **Tag QK895**; clicking one adds it (Added: Flight QK8…).
5. The window: each photo shows "Had: …" and only what it got under "Added"; no example flight number in the text.
6. A photo with `Aircraft|Flight|AT210` and `Aircraft|From|LHR`.
   - **Expected:** nothing added: "AT210 flies CMN → YYZ, not what the photo says".
7. A photo without route keywords.
   - **Expected:** "no route keyword: add …".

## The flight report

Automated: `cargo test -p keepsake-core --test aircraft_tests flight_report`

Manual (both OSes):
1. Tools → Report → **Flights**.
   - **Expected:** one row per flight photographed, newest first: date and time, flight, from and to with countries, airline, registration, type, photos; "N photos with a registration have no route yet".
2. Type in Find (an airline, airport or registration); click a column heading.
   - **Expected:** filtered; sorted.
3. Click a date.
   - **Expected:** that flight's photos open.
4. **Export to CSV…**.
   - **Expected:** a CSV with Date, Time, Flight, From, From country, To, To country, Airline, Registration, Type, Photos, First photo.

---

## Add route at OpenSky's limit

Automated: `cargo test -p keepsake-core --test aircraft_tests opensky_s_limit`

Manual (both OSes; at OpenSky's limit):
1. Add route on a photo whose day is not asked yet (A7402789.ARW).
   - **Expected:** within seconds, "OpenSky's limit is reached (it allows more at <date time> UTC); Add route goes on by itself then." — not "Asking OpenSky…" for ever.
2. Leave Keepsake open past that time.
   - **Expected:** the photos waiting are asked about by themselves; none shows Failed.

---

## Add route: the flight in or out the source did not see

Automated: `cargo test -p keepsake-core --lib missing_end` and `cargo test -p keepsake-core --test aircraft_tests flight_in_from_over_the_ocean`

Manual (both OSes; Look registrations up online on):
1. Select A7402578.ARW (CN-RGY, 2026-06-07 20:00 Toronto) → Add route (run it again: the day is kept, only the callsign's route is asked).
   - **Expected:** "The source did not see the flight in or out: which is it?" with first "Flight in not seen (worked out from the next take-off): CMN (Morocco) → YYZ (Canada). Landed at YYZ before the photo; next took off from there at 02:30 UTC for CMN, so most likely came from there.", then RAM211B YYZ → CMN ("where the source lost it from the callsign's usual route").
2. Choose the first and Accept.
   - **Expected:** keywords Aircraft|From|CMN, From country|Morocco, To|YYZ, To country|Canada; no Flight keyword (add Aircraft|Flight|AT210 by hand if wanted).
3. A photo taken 20 minutes before a take-off seen.
   - **Expected:** only the take-off, as before.

---

## National aircraft registers

Automated: `cargo test -p keepsake-core --lib register` and `cargo test -p keepsake-core --test aircraft_tests national`

Manual (both OSes):
1. Settings → Read aircraft → **National aircraft registers** → Transport Canada → **Download (about 4.6 MB)**.
   - **Expected:** "Downloading…", "Importing…", then "34,9xx aircraft, file of <date>" and "… aircraft imported."
2. **Update now** again.
   - **Expected:** "Already up to date." (nothing downloaded).
3. FAA → **Download (about 73.0 MB)**.
   - **Expected:** a minute or two; then about 320,000 aircraft.
4. Select a photo of C-FJZS (or another Canadian or US registration).
   - **Expected:** the inspector shows "Transport Canada — registered", Type "Boeing 777-300ER (777-333ER)", Owner "Air Canada", Serial, Transponder; Built "from Transport Canada's register".
5. Read aircraft on a photo whose registration is misread one character off (for example C-FJ2S).
   - **Expected:** C-FJZS offered ticked, C-FJ2S beside it unticked, with the type and airline from the register.
6. **Remove**.
   - **Expected:** "Not downloaded."; the inspector's register rows go.

## Flightradar24: new registrations only, and on their own

Manual (both OSes; needs the token):
1. Settings → Read aircraft → Look up aircraft on Flightradar24.
   - **Expected:** "N registrations: … found in the last 30 days, M new." and **Look up M new registrations**; **Look up a new registration on its own when it is tagged on a photo** ticked.
2. Add the keyword `Aircraft|Registration|<one never asked>` to a photo and wait a minute.
   - **Expected:** it is looked up (the inspector's Flightradar24 rows appear if it flew lately), and M goes down by one.
3. Untick the setting, tag another new registration.
   - **Expected:** nothing is asked until **Look up … new** is clicked.

---

## Add route: a flight the source did not see

Automated: `cargo test -p keepsake-core --lib missing` and `cargo test -p keepsake-core --test aircraft_tests accepting`

Manual (both OSes):
1. Add route on A7401009.ARW (SP-LSC, 19 May 2026), **Ask again** if it shows the old answer.
   - **Expected:** "The source missed a flight between these: which is it?" with LOT8N WAW → YYZ (taken … after landing) and "Flight not seen (worked out …)": YYZ → WAW, "Between landing at YYZ (21:22 UTC) and next taking off from WAW (10:52 UTC, next day)".
2. Choose YYZ → WAW and **Accept**.
   - **Expected:** the photo's keywords are From YYZ, To WAW and their countries; the From WAW, To YYZ and Flight LOT8N accepted before are gone.

---

## Look up aircraft on Flightradar24

Automated: `cargo test -p keepsake-core --test aircraft_tests flightradar24`

Manual (both OSes; needs a Flightradar24 API plan and its token saved):
1. Settings → Read aircraft → Flightradar24 API token → **Look up aircraft on Flightradar24**.
   - **Expected:** what it finds (type, airline, transponder code; no build year), about 2 credits per aircraft found, and "0 of N registrations looked up".
2. Click **Look up all N registrations**.
   - **Expected:** "(looking up…)" and the count going up about 10 a minute; **Stop** ends it after the registrations in hand; Look up again goes on with those left.
3. When done, Add route (OpenSky) on a photo of an aircraft adsbdb does not know but that flew lately.
   - **Expected:** its transponder code is known; Read aircraft offers its type and airline.
4. Select a photo with a registration that was found (for example A7_05212.ARW, PH-BKO).
   - **Expected:** the inspector's aircraft block shows Flightradar24 (kept until …), Type "Boeing 787-10 (B78X)", Airline "KLM", Transponder "485F82", Seen flying (a date). One not found says it did not fly in the four weeks asked about.
5. 30 days later (not checked by hand): what was found is deleted and the registrations can be looked up again.

---

## Add route from Flightradar24

Automated: `cargo test -p keepsake-core --test aircraft_tests flightradar` and `cargo test -p keepsake-core --lib flightradar`

Manual (both OSes; needs a Flightradar24 API plan):
1. Settings → Read aircraft → Find the route online → **Flights from: Flightradar24**.
   - **Expected:** the OpenSky client box goes; a Flightradar24 API token box says what is sent, 3 credits per flight, and that answers are kept 30 days.
2. Paste the token from Key management on fr24api.flightradar24.com and click **Save**, then **Test**.
   - **Expected:** "Saved." and "Flightradar24 accepted the API token." (no credits used). A photo older than the plan covers says "your API plan gives flights from … on; this photo is older". A wrong token: "Flightradar24 refused the API token…".
3. Right-click A7_05212.ARW (PH-BKO, 1 April 2025) → **Add route…**.
   - **Expected:** "Asking Flightradar24…", then the flight (for example YYZ → AMS, Flight KL692) without any transponder code. Tick the keywords to keep and **Accept**.
4. Add route on it again.
   - **Expected:** answered at once from what is kept (no credits); **Ask again** asks Flightradar24 once more.
5. Choose OpenSky again in Settings.
   - **Expected:** the window uses OpenSky's answers and the transponder code field returns; the keywords accepted stay.

---

## Add route: a transponder code typed, a photo's time zone

Automated: `cargo test -p keepsake-core --test aircraft_tests typed time_zone`

Manual (both OSes):
1. Add route on A7_05212.ARW (PH-BKO).
   - **Expected:** "The transponder code of PH-BKO is not known: neither adsbdb nor OpenSky's aircraft database lists it. Type it below…", and a **Transponder code** field.
2. Type `PH-BKO` and click **Use**.
   - **Expected:** "A transponder code is six digits and letters A–F". Type the real code (from a flight-tracking site: Mode S / ICAO 24-bit address) and click **Use**.
   - **Expected:** OpenSky is asked; the field shows the code with "(typed)" and **Change**. Another photo of PH-BKO uses it too.
3. On a photo, choose a **Time zone** (for example UTC+01:00).
   - **Expected:** the clock time stays (15:56), the UTC time moves ("15:56 (UTC+01:00) · 14:56 UTC"), "kept in the sidecar" shows, and the flight is looked for at that time. The Inspector shows the new time and Time source sidecar. The photo file is not changed.
4. With **Camera clock on Eastern time** ticked, set a photo to UTC−05:00 by hand.
   - **Expected:** it stays UTC−05:00 (not moved to −04:00 in summer).

---

## Add route: Eastern clock with daylight saving, Ask again, the window

Automated: `cargo test -p keepsake-core --test aircraft_tests ask_again eastern` and `cargo test -p keepsake-core --lib route`

Manual (both OSes):
1. Right-click a photo with an `Aircraft|Registration|…` keyword, for example A7_05212.ARW (1 April 2025), and choose **Add route…**.
   - **Expected:** each photo is one row, with the picture on the left and its text beside it, never over it. The name and the registration are on top, then "Taken 2025-04-01 15:56 (UTC−05:00) · 20:56 UTC". A flight found is in a box: the route (from → to) in bold, the flight number, when the photo was taken in it, and the keywords to tick.
2. Tick **Camera clock on Eastern time, changed for daylight saving**.
   - **Expected:** the line says "Taken 2025-04-01 15:56 (UTC−04:00) · 19:56 UTC", and the flight is looked for an hour earlier. A January photo stays UTC−05:00. A photo marked another time zone (for example UTC+01:00) is unchanged.
3. Click **Ask again** on a photo.
   - **Expected:** "Asking OpenSky…" for a moment, then the answer again, newly asked. With several photos, **Ask again for all** does the same for every photo.
4. Settings → Read aircraft.
   - **Expected:** the same **Camera clock on Eastern time** box is ticked under Find the route online.
5. The photo files and their capture times in the Inspector are not changed by the setting.

---

## Transponder codes from OpenSky's database (Add route for aircraft adsbdb does not know)

Automated: `cargo test -p keepsake-core --test aircraft_tests opensky` and `cargo test -p keepsake-core --lib built`

Manual (both OSes):
1. Settings → Read aircraft → Build years (OpenSky). With the file downloaded before this version:
   - **Expected:** "On this computer, without the transponder codes. Download it again to keep them." and **Download again (94.5 MB)**.
2. Click **Download again** and wait.
   - **Expected:** "On this computer." The file `aircraft-built.tsv` (in the app's models folder, `opensky-aircraft`) starts with `#keepsake-aircraft` and is about 3 times larger than before.
3. Add the keyword `Aircraft|Registration|PH-BKO` to A7_05212.ARW (1 April 2025), then right-click → **Add route…**.
   - **Expected:** if OpenSky's April 2024 database lists PH-BKO, its flight near 20:56 UTC is found (or "no flight near the time"); if not, "The transponder code of PH-BKO is not known".
4. A registration adsbdb did not know is asked again 30 days later, in the background (not checked by hand).

---

## A photo asked about is read next

Automated: `cargo test -p keepsake-core --test aircraft_tests a_photo_asked_about_now`

Manual (both OSes):
1. Right-click a folder or dates with many aircraft photos → **Read aircraft**. Leave it running.
2. While it runs, right-click one photo from elsewhere → **Read aircraft**.
   - **Expected:** that photo is read within about 10 seconds (the photo being read finishes first), and its review shows. The folder then goes on.
3. Do the same with **Add route…** on one photo while another Add route runs.
   - **Expected:** the photo picked is asked about first.

---

## Add route (the flight a photo shows, from OpenSky)

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft::route
cargo test -p keepsake-core --test aircraft_tests --test catalog_tests --test safety_audit_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftRoute.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts -g "Add route"
```

Manual (both OSes). You need a free OpenSky account with an API client (opensky-network.org → your account → API client), and Read aircraft and Look registrations up online on.
1. Right-click a photo. **Expected:** **Add route…** is greyed out; hovering says to turn on Find the route online (OpenSky).
2. Settings → Read aircraft → tick **Find the route online (OpenSky)**. **Expected:** the text says what is sent ("…This tells OpenSky when you photographed that aircraft. No photo is sent."), and an **OpenSky API client** block with Client ID and Client secret. Fill both and **Save**. **Expected:** "Saved." and the secret is not shown again. Windows: Credential Manager → Windows Credentials has `opensky-client-id` and `opensky-client-secret` under Keepsake; macOS: Keychain Access has them. `config.toml` and the log do not contain them.
3. **Test**. **Expected:** "OpenSky accepted the client ID and secret." With a wrong secret (Remove, save a wrong one, Test): "OpenSky refused the client ID and secret…".
4. Pick a recent (2023 or later) airport photo with an accepted registration, for example C-GBIJ on 31 May 2026 at 12:31 UTC. Right-click → **Add route…**. **Expected:** "Asking OpenSky…", then "YYZ (Canada) → Not known · Flight RV2000 (callsign ROU2000)" and "Taken in the air, soon after take-off (12:16 UTC)", with ticked keywords From YYZ, From country Canada, Flight RV2000. An aircraft landing from Frankfurt (D-ABVZ, 5 May 2024) gives "FRA (Germany) → YYZ (Canada) · Flight LH470".
5. Untick one keyword and **Accept**. **Expected:** "Added: …"; the inspector shows the keywords ticked, under Aircraft; the photo's `.xmp` sidecar has them; the original's modified time is unchanged.
6. Add route on a 2018–2022 photo. **Expected:** "OpenSky knows no flights of this aircraft that day. Its history goes back to about 2023…". On a photo whose time is far from any flight: "No flight near this time… Shift time".
7. Add route on a photo without a registration. **Expected:** "No registration: read the aircraft first…", and nothing is sent.
8. Add route again on the same photos. **Expected:** the answer is immediate (kept; nothing is asked again).
9. Wi-Fi off, Add route on a new day. **Expected:** "Asking OpenSky…" stays, the photo is tried again later; no keyword is written. Wi-Fi on: it is found.
10. Settings → **Remove**, untick the setting. **Expected:** Add route… is greyed out again.

---

## The aircraft's age (built year, age today and in the photo)

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests --test report_tests --test catalog_tests --test safety_audit_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftAge.test.ts src/unit/aircraftReview.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts e2e/mocked/report.spec.ts
```

Manual (both OSes), with Read aircraft on and a library that has photos with `Aircraft|Registration|…` keywords:
1. Settings → Read aircraft. With **Look registrations up online** off, there is no **Build years (OpenSky)** block. Tick it. **Expected:** the block appears with **Download it (94.5 MB)**, and the lookup's text says the build year is looked up on this computer and nothing more is sent.
2. Click **Download it**. **Expected:** a progress bar, then "On this computer." The file is `aircraft-built.tsv` in the user cache folder (Windows `%LOCALAPPDATA%\keepsake\models\opensky-aircraft\`, macOS `~/Library/Caches/keepsake/models/opensky-aircraft/`), about 4.8 MB; the 94.5 MB CSV is gone.
3. Select a photo of an aircraft that OpenSky knows (for example EI-EFY or G-STBA, or one of yours). **Expected:** in the inspector, **Aircraft age** "about N years (built YYYY)", counted to today, **Age in this photo** "about M years (built YYYY, photographed YYYY)", and "Built: REG: from OpenSky". An undated photo has no "Age in this photo".
4. Press Enter, then I (information panel). **Expected:** the same two lines among the facts.
5. Select a photo whose registration OpenSky does not know. **Expected:** "When REG was built is not known." Type `2014-03-05` in **Aircraft built** and press Save. **Expected:** "Aircraft age" now exact (no "about"), "typed by you", and every photo of that registration has the keyword `Aircraft|Built|2014` (check another one; its `.xmp` sidecar has it too). The original files' modified times do not change.
6. Type `soon` and Save. **Expected:** a red message "soon is not a year (2014) or a date (2014-03-05)"; nothing changes. **Forget** removes the typed year (and its keyword); OpenSky's comes back if it has one.
7. Right-click photos → **Read aircraft** on photos of a registration OpenSky knows. **Expected:** the review window offers "Built YYYY (OpenSky)" ticked, and the registry line ends "built YYYY". Accept: the photo gets `Aircraft|Built|YYYY`.
8. Tools → Report → Aircraft → **Registrations**. **Expected:** **Built** and **Age** columns; click **Age**: oldest first, unknown ("—") last; click again: youngest first. Export to CSV: the last column is Built.
9. Photos looked up with an older version (before this version): leave the app idle with Read aircraft and the lookup on. **Expected:** in the log, "aircraft lookup asked again" about one registration a second, once each, then nothing.
10. Wi-Fi off, then **Download it**. **Expected:** "The download failed: …" in Settings, no file left, the ages already kept still shown.
11. Settings → **Delete it**. **Expected:** the block offers the download again; years already kept and keywords stay.

---

## Aircraft report: drill down from airline to type to registration

Automated (run here and in CI):
```
cargo test -p keepsake-core --test report_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftReport.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/report.spec.ts
```

Manual (both OSes), with a library that has aircraft keywords (accepted from Read aircraft, or typed):
1. Tools → **Report** → **Aircraft**. **Expected:** below By year, **Airline › Type › Registration** is chosen: one line per airline with its photos, most first, and "N types" beside the name.
2. Click the arrow of an airline. **Expected:** its types under it, each with its photos and "N registrations". Click a type's arrow: its registrations, each with its photos.
3. Photos of an airline that name no type are in a last line "No type named"; without a registration, "No registration named".
4. Click a registration's name. **Expected:** the library shows exactly those photos, headed "Airline › Type › Registration"; **Report** in the heading leads back with the same lines open.
5. **Expand all** shows every line; **Collapse all** only the airlines. Type a registration in Find: only its airline, type and itself are shown, opened.
6. Airlines, Types and Registrations beside it show the tables as before. **Export to CSV…**: the file ends with lines "Airline > Type > Registration" holding the registration, its photos, airline and type.

---

## Read aircraft: a picked photo shows what was read; Read again

Automated (run here and in CI):
```
cargo test -p keepsake-core --test aircraft_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts
```

Manual (both OSes), with Read aircraft on:
1. Pick one photo of an aircraft whose registration or airline can be read → right-click → **Read aircraft**. **Expected:** within a few seconds the window lists the photo with what was read, ticked, with Accept, Dismiss and Read again. This also holds for a photo that got its keywords earlier as another photo's neighbour.
2. Pick one photo with no aircraft (or nothing painted that can be read) → Read aircraft. **Expected:** "1 of 1 photos read." and "No registration, airline or type was found on this photo."
3. In the window, **Read again** on a photo. **Expected:** "Reading…", then the photo is listed again waiting for review with the new read. Tick "Show accepted and dismissed too": accepted and dismissed photos have Read again too. Keywords accepted before stay.
4. **Read all again** with a few photos. **Expected:** all are read again and wait for review. With more than 20 photos it asks first.
5. A folder or dates → Read aircraft. **Expected:** as before: photos accepted as neighbours are not asked about again.

---

## The app is slow: thumbnails that cannot be made are not tried again

Automated: `cargo test -p keepsake-core --test aircraft_tests --test ai_tests --test render_tests`

Manual (both OSes), with a library that has raw files without a built-in preview and faces, tags or Read aircraft asked for them:
1. Start the app and leave it five minutes. Settings → **Open log folder**, newest log. **Expected:** each such file has at most a few "render failed: cannot render … (no embedded preview)" lines and one "no thumbnail can be made: …"; the same file does not come back every 15 seconds.
2. Use the app meanwhile. **Expected:** it answers at once; few or no "slow view_rows" lines.

---

## Read aircraft reads only the text on the aircraft

1. Settings → Read aircraft (already on, from an earlier version). **Expected:** "The aircraft finder is not downloaded…" with **Download it (35.9 MB)**. Click it. **Expected:** a download bar, then the line goes away.
2. Read aircraft on a photo with signs, a terminal or vehicles beside the plane (DSC03242.ARW, the KLM 747 by a restaurant). **Expected:** KLM and PH-BFA; nothing from the signs.
3. A photo with your signature in a corner. **Expected:** the signature is not read.
4. A distant aircraft (A7202535.ARW, Interjet). **Expected:** XA-MBA and Interjet.
5. A big aircraft filling most of the photo (DSC03440.ARW, Saudia). **Expected:** Saudia.
6. A close-up of a tail or a fuselage. **Expected:** read as before (no aircraft found means the whole photo is read).
7. On a new computer, turning Read aircraft on downloads the text models and the finder together (131.7 MB).
8. On macOS: the same. Originals: unchanged.

---

## Read aircraft lists only what can be accepted

1. Right-click a folder or dates read before (with many photos where nothing was found) → **Read aircraft**. **Expected:** the list shows only photos with something ticked to accept; no "Nothing to keep" photos. "N photos to review" counts only those.
2. Raise the **Registration**, **Airline** and **Type** sliders. **Expected:** photos with nothing left at those levels leave the list, and "N more photos with marks below these levels" appears. Lower them again. **Expected:** the photos come back.
3. Tick **Show accepted and dismissed too**. **Expected:** every photo, including those found to have nothing (Dismissed).
4. Read aircraft on new photos with no aircraft (a landscape tagged Airplane by mistake). **Expected:** they don't appear to review.
5. Tools → Report → Aircraft. **Expected:** "Waiting for review" counts only photos with something to accept (10 or so on the owner's library, not about 3,000).
6. On macOS: the same. Originals: unchanged.

---

## Sortable report columns

1. Tools → **Report** → **Library**, by **Year**. Click **Photos**. **Expected:** the years with the most photos first, an arrow ▼ by Photos; **Unknown** still last. Click **Photos** again. **Expected:** fewest first (▲), Unknown last.
2. Click **Year**. **Expected:** oldest year first; again: newest first.
3. Click **Size**, then switch to **Camera**. **Expected:** the cameras sorted by size too.
4. Click a row's name. **Expected:** its items, as before. Click **Report** in the heading. **Expected:** the same table, still sorted.
5. **Aircraft**: in the Airlines table click **Registrations**, **Seen**, **Airline** or **Type** (in Types and Registrations), and the name. **Expected:** each sorts; a second click turns it over. Find still filters the sorted list.
6. In **By year**, click **Photos** and **Named**. **Expected:** sorted; **Undated** stays last.
7. Keyboard: Tab to a heading and press Enter. **Expected:** it sorts.
8. On macOS: the same.

---

## Read aircraft: neighbours accepted, the list order

1. Right-click a day with bursts of aircraft photos → **Read aircraft**, and wait for "N of N photos read.".
2. **Expected:** the photos offering the most marks (registration, airline and type) come first, and among those the ones read more surely; photos offering nothing are near the end.
3. Accept a photo whose neighbours (taken within the same-shot seconds, alike) are ticked under it. **Expected:** the photo and the ticked neighbours leave the list at once; "N photos waiting for review" drops by all of them.
4. Tick **Show accepted and dismissed too**. **Expected:** those neighbours say Accepted; dismissed photos are at the very end.
5. Close the window and right-click the same day → **Read aircraft** again. **Expected:** the neighbours accepted in step 3 are not waiting again.
6. Untick a neighbour, then accept its photo. **Expected:** the unticked neighbour stays in the list, waiting.
7. Dismiss a photo, then accept its neighbour with the dismissed one ticked. **Expected:** the dismissed photo stays dismissed (it gets the keywords).
8. **Accept all shown** on a list with bursts. **Expected:** every photo is accepted once; no photo is accepted a second time on its own.
9. Start reading many photos and press **Stop**. **Expected:** it says "Stopped: N of M read." and keeps saying it.
10. On macOS: the same. Originals: unchanged.

---

## A month with fewer than 31 days

1. In the calendar, right-click a month with 30 days (September 2019) → **Read aircraft**. **Expected:** the window opens and reads; no "not a date" error.
2. The same on February (2019, and 2020, a leap year) and on a 31-day month (January 2019). **Expected:** each works; the window's photos are that month's only.
3. Right-click a 30-day month → **Tag photos**, and → **Find duplicates**. **Expected:** both run with no error.
4. On macOS: the same.

---

## Aircraft report

Use your library (it is only read).

1. Tools → **Report**. **Expected:** **Library** and **Aircraft** at the top; Library is the report as before.
2. Click **Aircraft**. **Expected:** within a few seconds, Aircraft photos (about 46,500 on the owner's library) with the distinct shots under it (about 41,800), Airlines (75), Types (65), Registrations (462), each with how many photos name one, and Waiting for review. A line says how many aircraft photos name an airline, type or registration.
3. **By year**. **Expected:** one row a year, oldest first, undated last; a pale bar for all aircraft photos and a solid part for those naming something; the numbers beside it.
4. The table: **Airlines** first, most photos first (Air Canada at the top on the owner's library). Click **Types**, then **Registrations**. **Expected:** the columns change (an airline row has no Airline column, a registration row no Registrations column); "Seen" shows the first and last day.
5. Type `klm` in Find. **Expected:** only the rows naming KLM (its registrations and types too). Type something that is nowhere. **Expected:** "Nothing matches".
6. Clear Find and click a registration's name. **Expected:** the library shows that registration's photos, as many as the row said, under **Report › Registration …**. Click **Report**. **Expected:** back on Aircraft, on the Registrations table.
7. **Export to CSV…**, save, and open the file in Excel. **Expected:** the totals, then every airline, type and registration with their columns; accented names read right.
8. Accept a read in the Read aircraft review window, come back and click **Refresh**. **Expected:** the totals and tables include it.
9. On macOS: the same.
10. Originals: unchanged.

---

## Read aircraft: misread registrations, the same-shot slider, Tag with AI to the same shot

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts src/unit/aircraft.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts
```

Manual (both OSes):
1. Read aircraft on A7202143.jpg (Edited/WebSite/Air Brussels). **Expected:** Registration OO-SFO and Airline Brussels Airlines are offered. (Only the tail's copy is read; the small slanted one on the wingtip is not found.)
2. In the review window, find the fourth slider, **Same shot**, set to ±10 s. Move it to 30 s. **Expected:** the neighbours line reads "Taken within ±30 s by the same camera and lens"; more photos of a burst appear. Close and open the window again. **Expected:** it is still 30 s. Set it back to 10.
3. A burst shot with two lenses (or two cameras). **Expected:** photos taken with the other lens are not listed as neighbours.
4. Tag with AI (Claude, ChatGPT or Gemini) one photo of a burst whose photos have been analysed by On-device AI. **Expected:** the alike photos within the slider's seconds, from the same camera and lens, get the same tags; the inspector's "which AI tagged it" names that AI for them. Photos from another lens, or further apart in time, get nothing.
5. Read aircraft on the RAW A7202143.ARW (2019, January). **Expected:** OO-SFO and Brussels Airlines.
6. Read aircraft on A7202202.ARW (2019, January; C-FVLU). **Expected:** C-FVLU, Air Canada, Boeing 787-9 (adsbdb) and Boeing 787 Dreamliner all ticked.
7. Read aircraft on a folder or dates with hundreds of aircraft photos. **Expected:** the window fills in as they are read, and when reading ends it says "N of N photos read." within a few seconds, not "Reading…" for ever. Moving a slider re-sorts within a second or two; **Show more** brings thumbnails and neighbours for the next photos. **Accept all shown** gives a photo's keywords to its alike neighbours too, also for photos further down.
8. Read aircraft on A7202769.jpg (Edited/WebSite/Air Lingus). **Expected:** EI-EWR and Airbus A330-200; with the online lookup on, Aer Lingus from adsbdb.
9. Read aircraft on A7202535.ARW (2019, January; an Interjet A320 far off). **Expected:** XA-MBA and Interjet.
10. Originals: unchanged.

---

## Read aircraft: online lookup, the same plane, its burst

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts
```

Manual (both OSes). A library opened by this build moves to schema 17 (older builds cannot open it after); back the catalog up first.
1. Settings → Read aircraft: **Look registrations up online (adsbdb.com)** is off. Turn it on. **Expected:** the note says only the registration is sent.
2. Read aircraft on a photo whose registration is clear and current (for example an Air Canada C-F… or C-G…). **Expected:** a line "Registry (adsbdb): C-F…: <type>, <airline>, Canada", and Type and Airline marks labelled "(adsbdb)", ticked. If a painted type was read and differs (lower the Type slider to see it), it is unticked.
3. A registration no longer flying (VT-JEX). **Expected:** "adsbdb does not know VT-JEX"; only what was read is offered.
4. Read the same photo again. **Expected:** the registry line is there at once; adsbdb is not asked again (the log shows no new "aircraft lookup").
5. A photo from a burst (several shots seconds apart). **Expected:** "Taken within 10 s by the same camera": the near-identical ones ticked with "+2 s, 96% alike", a different plane unticked; photos not analysed by On-device AI say "not compared yet". Accept: the ticked ones get the same keywords (check one in the inspector).
6. After accepting a photo with a registration and an airline or type, if other photos in the library have that registration but lack them. **Expected:** a panel "N other photos of <registration> lack <…>" with **Add to N photos**; after it, those photos have the keywords. **Not now** closes it.
7. Turn the lookup off. **Expected:** no new lookups; answers kept before are still shown.
8. Originals: unchanged.

---

## Read aircraft: the review window

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests
cd app/ui; pnpm exec vitest run src/unit/aircraftReview.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts
```

Manual (both OSes), with Read aircraft on. A library opened by this build moves to schema 16 (older builds cannot open it after).
1. Select a few aircraft photos → right-click → **Read aircraft**. **Expected:** a window in the middle of the screen, "Read aircraft: N photos", "Reading… x of N read" with Stop, three sliders (Registration 80%, Airline 85%, Type 70% the first time), and each photo appearing as it is read with what was found, ticked, each with its confidence (the type from the look says "(its look)"), and "Also read, below your confidence" for the rest.
2. Nothing is a keyword yet: select one of the photos (window closed or not) and look at its keywords. **Expected:** no new Aircraft keywords.
3. Move the Type slider down to 60. **Expected:** at once, painted types read between 60 and 70% are offered (in place of the look), with no reading again. Move Airline down: more airlines are offered, maybe some wrong ones; move it up: fewer.
4. Untick a wrong mark on one photo and press **Accept**. **Expected:** the photo leaves the list; its keywords are the ticked ones only, and the inspector's Tagged with AI shows them as from the Aircraft reader.
5. **Dismiss** another. **Expected:** it leaves the list, no keyword added. **Accept all shown** accepts the rest. Tick "Show accepted and dismissed too": every photo is there, marked Accepted or Dismissed.
6. Close and open Settings → Read aircraft. **Expected:** "Offered from: registration …%, airline …%, type …%" as last set. Read aircraft again: the sliders start there.
7. Right-click a folder (By folder) or a year, month or day → **Read aircraft**. **Expected:** the same window for its photos tagged Airplane, Helicopter or Airport. Photos read with an earlier version are read again; those read with this one are shown at once.
8. **Stop** while reading. **Expected:** "Stopped: x of N read."; what was read can still be reviewed.
9. With Read aircraft off: the window says "Turn on Read aircraft in Settings first." with **Open Settings**.
10. Originals: unchanged (only read).

---

## Read aircraft reads more of what is painted

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests
```

Manual (both OSes), with Read aircraft on:
1. Find a photo taken from below with the registration painted under the wing (for example DSC05834 of 24 December 2017). Right-click it → **Read aircraft**. **Expected:** its keywords include `Aircraft|Registration|VT-JEX` (or that aircraft's registration).
2. A photo with the type painted by the door, in any mix of capitals (DSC05972: `Boeing 777-300ER`). **Expected:** `Aircraft|Type|Boeing 777-300ER`, and `Aircraft|Airline|Jet Airways`.
3. A photo of an airline that no longer flies (Air Berlin, US Airways, Jet Airways…). **Expected:** the airline is given.
4. A few photos that gave nothing before and have no readable text. **Expected:** still nothing (no made-up marks).
5. Photos already read are not read again by a folder or dates: select them and choose Read aircraft to read them with this version.

---

## The sidebar tree keeps its place

Automated (run here and in CI):
```
cd app/ui; pnpm exec vitest run src/unit/treeMemory.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/tree-place.spec.ts
```

Manual (both OSes):
1. Sidebar → **By date**. Open several years and months so the tree is longer than the window, and scroll it down to a month near the bottom.
2. Right-click that month → **Tag photos**. **Expected:** while the window counts up and when it finishes, the tree stays where it is: it does not jump to the top, and no year or month closes. The counts may change in place.
3. **By folder**: open a drive and some folders, scroll down, right-click a folder → **Scan again** (or Read aircraft). **Expected:** the same: the tree stays where it is.
4. Right-click any entry and press Esc, or click elsewhere. **Expected:** the tree does not move.
5. Scroll each tree to a different place, close Keepsake and start it again. **Expected:** the tree you left open comes back with the same years, months or folders open and scrolled to where it was (after a moment, as its levels load). Switch to the other tree: it is where you left that one.
6. Change a filter (a camera, a tag). **Expected:** the tree keeps its open levels and its place; only the counts change.

---

## Edit suggestions (ADR-042)

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::suggest
cargo test -p keepsake-core --test suggest_tests
cd app/ui; pnpm exec vitest run src/unit/editAdvice.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/edit-advice.spec.ts
```

Before you start: Settings → Open in has Photoshop and Topaz Photo for your photo types (for example `arw, jpg`). For step 5, Settings → Tag with AI has a key for at least one AI. Use a test library or note that the suggestions are stored in the catalog (nothing is written next to the photos).

Manual (both OSes):
1. Right-click a photo in the grid. **Expected:** the menu has **Edit suggestions…** below Name and find. On a video it is greyed out.
2. Choose it. **Expected:** a window "Edit suggestions: <name>", briefly "Measuring the photo…", then a sentence ("Keepsake measured the photo and found N things to look at." or "Nothing stands out…") and a numbered list. Each item has a title, why, a **Photoshop:** line naming a Camera Raw slider or tool with a value, and, where Topaz Photo has a tool for it, a **Topaz Photo:** line.
3. Try a dark photo, a photo with a white sky, a high-ISO night photo and a photo with a tilted horizon. **Expected:** respectively "Brighten the photo" (Exposure +…), "Recover the highlights", "Reduce the noise" (Denoise), "Straighten it" (about N° clockwise or counter-clockwise, the right way round). A well-exposed photo gets few or none. Open **What Keepsake measured**: eight lines (Brightness … Level) that match what you see.
4. **Open in Photoshop**. **Expected:** the original opens in Photoshop; the window says "Opened with Photoshop". The same for **Open in Topaz Photo**. With a program not set up for that file type, its button is greyed out and its tooltip says to add it in Settings → Open in.
5. Under the list: the line says it sends a 1024-pixel preview and the measurements to the AI, by its company, and roughly what it costs, and that the original is not sent. With keys for more than one AI, pick one. Press **Ask Claude** (or ChatGPT / Gemini). **Expected:** "Asking Claude…", then within a minute "From Claude (<model>)" with a summary and suggestions that mention what is in the photo (for example something to remove, or a crop). No person is named.
6. Close the window and open it again on the same photo. **Expected:** everything, the AI's answer too, is shown at once (no "Asking…", nothing sent again). **Measure again** measures anew and the AI's answer is gone; **Ask … again** asks again.
7. Press Ask and then **Stop** at once. **Expected:** "Asking…" goes away and nothing is charged (if it was already sent, its answer may still appear next time).
8. With no AI key at all. **Expected:** a line saying to add a key in Settings → Tag with AI; no Ask button.
9. A wrong key (edit it in Settings to something invalid but of the right shape). **Expected:** "<AI> could not answer: <AI> did not accept the API key: check it in Settings."
10. A photo with no thumbnail yet (just added). **Expected:** "Making the preview first…", then the suggestions.
11. Open a photo in the viewer. **Expected:** an **Edit suggestions** button in the bar; it opens the same window. Esc closes it.
12. Originals: compare a photo's file size and modified time before and after steps 2–7: unchanged. No new file next to it.

---

## Read aircraft for a folder or dates (ADR-041)

Automated (run here and in CI):
```
cargo test -p keepsake-core --test aircraft_tests
cd app/ui; pnpm exec vitest run src/unit/aircraft.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts e2e/mocked/folder-tree.spec.ts e2e/mocked/ai.spec.ts
```

Manual (both OSes), with Read aircraft on (Settings) and a folder whose photos were tagged (Tag photos):
1. Sidebar → **By folder**. Right-click a folder with aircraft photos → **Read aircraft**. **Expected:** a window in the corner, "Reading aircraft in <drive> › <folder>", saying it reads the photos tagged Airplane, Helicopter or Airport in this folder; then "N of M read…" counting up, where M is the aircraft photos in the folder and the folders in it (fewer than the folder holds).
2. Let it finish. **Expected:** "M of M aircraft photos read." Select one of them: its keywords include what is painted on the aircraft (`Aircraft|Registration|…`, `Aircraft|Airline|…`), and Tagged with AI has **Aircraft reader**. A photo in the folder with no aircraft tag has no new keywords.
3. Right-click the same folder → Read aircraft again. **Expected:** it finishes at once ("M of M aircraft photos read."): no photo is read twice. Add new aircraft photos to the folder, tag them, and ask again: only the new ones are read.
4. **Stop** part-way. **Expected:** "Stopped: N of M read. Keywords already added stay." Asking again carries on with the rest.
5. A folder never tagged (or with no aircraft). **Expected:** "No photos tagged Airplane, Helicopter or Airport in this folder. Tag the photos first (Tag photos)."
6. Sidebar → **By date**. Right-click a year, month or day → **Read aircraft**. **Expected:** the same for the photos of those dates ("Reading aircraft in 2024").
7. With Read aircraft off. **Expected:** "Could not start: Turn on Read aircraft in Settings first." and **Open Settings**.
8. Originals: unchanged, as for Read aircraft on picked photos.

---

## Read aircraft (ADR-041)

Automated (run here and in CI):
```
cargo test -p keepsake-core --lib ai::aircraft
cargo test -p keepsake-core --test aircraft_tests --test xmp_tests
cd app/ui; pnpm exec vitest run src/unit/aircraft.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/aircraft.spec.ts
```
With the real models and a folder of aircraft photos of your own (never committed):
```
$env:KEEPSAKE_AIRCRAFT_SAMPLES = "C:\path\to\a few aircraft photos"
cargo test -p keepsake-core --test aircraft_tests -- --ignored --nocapture
```

Manual (both OSes):
1. Settings → **Read aircraft**. **Expected:** "Off." and "Turning it on downloads two text models once (95.9 MB)."
2. Tick **Read aircraft**. **Expected:** a download bar with Cancel; then "Ready." (after the first photo is read: "Ready, on the graphics card (DirectML)." on Windows, Core ML on a Mac). With On-device AI off it says the type is only read when painted on.
3. In the library, select a few photos of airliners taken side-on, close enough that you can read the registration when zoomed in. Right-click → **Read aircraft**. **Expected:** a window in the corner, "Reading aircraft: N photos", counting up; a few seconds a photo (longer for RAW files on a network drive). **Stop** leaves what was read; **Hide** makes it a small button.
4. When it says "N of N photos read.", close it and select one of the photos. **Expected:** the Inspector's keywords include what is painted on the aircraft, for example `Aircraft|Registration|C-FJZS`, `Aircraft|Airline|Air Canada` and, where the type is written by the door, `Aircraft|Type|Boeing 777-300ER`. Under **Tagged with AI** there is a row **Aircraft reader** with those keywords.
5. Type a registration (or an airline) in the search bar and pick the tag. **Expected:** the photos of that aircraft.
6. A photo with no type painted on it: **Expected:** often no `Type` keyword. When there is one (for example `Aircraft|Type|Boeing 737`), it is a guess from the look: check it. It is rarely given, and wide-bodies are often not told apart.
7. A photo that is not of an aircraft, or with no readable text: **Expected:** it is read and gets no keywords.
8. Read the same photos again. **Expected:** no keyword twice. A keyword you removed comes back if it is read again (a known limit).
9. Open a photo and press **Read aircraft** in the viewer. **Expected:** the same window for that one photo.
10. With Read aircraft off, right-click → Read aircraft. **Expected:** "Could not start: Turn on Read aircraft in Settings first." and **Open Settings**.
11. Disconnect the drive the photos are on and read one that has a thumbnail. **Expected:** it is read from the thumbnail: usually the airline only. One without a thumbnail waits.
12. Check an original's size and modified date before and after (or `keepsake verify`). **Expected:** unchanged. Its XMP sidecar (or the library's copy, for a folder added read-only) has the keywords and `keepsake:AITagSources` rows with `By` `aircraft`.
13. Untick Read aircraft, then **Delete the downloaded text models**. **Expected:** the keywords stay; the 95.9 MB is freed.

Command line:
```
keepsake ai aircraft status
keepsake ai aircraft read C:\path\to\photo.jpg
keepsake ai aircraft scan --tagged Airplane --limit 20
```
**Expected:** `status` names the two model files (or says how to install them); `read` prints the registrations, airlines and types found, what the picture looks like (three types with their probabilities) and every line of text with its confidence, and changes nothing; `scan` reads the items with that tag and adds the keywords, as the app does.

---

## CI on macos-15

Nothing to test in the app. On the pull request, check that a check named **macos-15 (Rust)** runs and passes next to **windows-latest**, and that no check named macos-14 is left waiting.

On a Mac: click a photo, then Ctrl+click another. Expected: both are selected and no menu opens; Ctrl+click it again and it is no longer selected. A two-finger click (or right-click) still opens the photo menu. On Windows: Ctrl+click toggles the selection and a right-click opens the menu.

---

## Face matching tuned (ADR-040)

Automated (run here and in CI):
```
cargo test -p keepsake-core --test face_store_tests
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/name-find.spec.ts e2e/mocked/people.spec.ts
```

Manual (both OSes), on a library where people are named:
1. Open Name and find on any photo. **Expected:** the suggestions waiting for each person are scored again: far fewer remain, and those are clearly them (on the product owner's library, about 16,000 became about 900).
2. Name and find someone; in Review, move **Looser ↔ Stricter**. **Expected:** after a moment the suggestions change (fewer when stricter); the next time the window opens it remembers the setting.
3. A photo of someone who was wrongly confirmed (e.g. the bald man with glasses confirmed as a woman): **Expected:** his other photos are no longer suggested for her.
4. After Confirm, press **Check <name>'s faces** (or click a name in the Inspector's **People**). **Expected:** her confirmed faces, least alike first (with a %); the wrong ones are near the top. Click them and press **Remove N faces from <name>**: **Expected:** they go from the list, their People keyword and face region are taken off, and they are not suggested for her again.
5. Very small faces (far away in group photos) are no longer suggested.

---

## Faces, step 5: People in the Inspector, faces in the viewer (ADR-040)

Automated (run here and in CI):
```
cargo test -p keepsake-core --test face_store_tests
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/people.spec.ts
```

Manual (both OSes), with Recognise faces on and someone named (step 3):
1. Select a photo of that person. **Expected:** the Inspector has **People** with their name, "N faces with no name." if others are in it, and **Name and find…**. A photo not searched yet says "Not searched for faces yet." and selecting it does not start a search. Videos have no People.
2. Double-click it, then press **P** (or the **Faces** button). **Expected:** a yellow box on each named face with the name under it (a suggestion shows "Name?"), a dashed white box on each face with no name. Zoom in and pan: the boxes stay on the faces and the names stay readable. **F** is still full screen.
3. Click (or right-click) a named box. **Expected:** a menu: **Name…**, **Not <name>**, **Not a face**. Choose **Not <name>**. **Expected:** the name goes from the box and from the Inspector, the People › <name> keyword goes from the photo, and Find more never suggests that face for them again.
4. Click a dashed box → **Not a face** (e.g. a face on a poster). **Expected:** the box goes and does not come back after Settings → Search all photos. (Limit: "not a face" is not written to the sidecar, so a catalog rebuild forgets it.)
5. Click a box → **Name…**. **Expected:** the Name and find window with that face picked.
6. Press **P** again. **Expected:** the boxes go.

---

## Faces, step 4: names in the sidecars and search (ADR-040)

Automated (run here and in CI):
```
cargo test -p keepsake-core --test xmp_tests --test face_store_tests --test rebuild_tests
```

Manual (both OSes):
1. Name a face (Name and find…) and confirm a few suggestions. **Expected:** each of those photos gets the keyword **People › Sara** (Inspector → Keywords), and the Tag list and the search bar's tags find Sara.
2. Open the photo's `.xmp` sidecar in a text editor (next to the photo, or in the library's mirror folder for a read-only drive). **Expected:** `mwg-rs:Regions` with a `mwg-rs:Name` Sara, `mwg-rs:Type` Face and an `mwg-rs:Area` (x, y the face's centre, w, h, normalized). The photo itself is not changed (its modified date stays).
3. Open the same photo in Lightroom Classic (or digiKam) after reading the metadata from the file. **Expected:** Sara's face region with her name.
4. In Lightroom, name another face on a photo (e.g. Bob) and save the metadata to the file. In Keepsake, Scan again that folder (or rebuild the catalog). **Expected:** Bob is one of the people, with that face confirmed; the Lightroom region is still there.
5. Reject a suggestion for Sara, then rebuild the catalog (`keepsake rebuild-catalog`). **Expected:** Sara and her confirmed faces come back; after Search all photos, the rejected face is not suggested for her again.
6. Remove Sara's only face from a photo (reject it in Review, or Delete all face data). **Expected:** the People › Sara keyword goes from that photo; a People › … keyword you typed yourself for someone who is not one of the people stays.
7. Settings → Delete all face data. **Expected:** the face regions Keepsake wrote are gone from the sidecars (other apps' regions stay), and the People keywords of its people are gone.

---

## Faces, step 3: Name and find (ADR-040)

Needs Settings → On-device AI and **Recognise faces** on. Names are kept in the catalog only for now (the sidecars come in the next step).

Automated (run here and in CI):
```
cargo test -p keepsake-core --test face_store_tests
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/name-find.spec.ts
```

Manual (both OSes), with your own photos of one person over several years:
1. Right-click a photo of that person → **Name and find…**. **Expected:** a window "Name and find: <file>", briefly "Looking for faces in this photo…" if it was not searched yet, then the faces in it, cut out (one face: already picked). A video's menu has the item greyed out; a photo with no faces says so.
2. Pick the face, type the name (e.g. Sara) and press **Name and find** (or Enter). **Expected:** "Finding Sara" and "Searching photos for faces: S of N done (W to go)…" while photos not searched yet are searched. **Show matches so far** shows what is found up to now; you can also close the window and come back later.
3. When every photo is searched: **Expected:** "F faces that may be Sara, best first (photos from Y1 to Y2)", grouped by year, newest year first. The years are about 3 either side of the photo you named.
4. Click any face that is not Sara. **Expected:** it fades with a red ✕ and the button says "Confirm F−1 faces". Press it. **Expected:** "F−1 faces confirmed as Sara; 1 face marked as not Sara."
5. Press **Find more**. **Expected:** new suggestions a few years further back (or on) than before; repeat. When there are no more: "No more faces like Sara's were found (photos from … to … looked at)." The faces you rejected never come back for Sara.
6. Right-click another photo of her → Name and find… and start typing "Sa". **Expected:** Sara is offered; naming the face Sara (any case) adds it to the same person.
7. In the viewer (double-click a photo), press **Name and find**. **Expected:** the same window for that photo.
8. Settings → Recognise faces. **Expected:** the people count includes Sara. Delete all face data forgets her too.
9. Originals are not changed (modified dates stay), and nothing goes over the network.

---

## Faces, step 2: searching photos for faces (ADR-040)

Names and Name and find come in the next step; this one finds and stores the faces. The first start upgrades the catalog (schema 13).

Automated (run here and in CI):
```
cargo test -p keepsake-core --test face_store_tests
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/faces.spec.ts
cd app/ui; pnpm test
```

Manual (both OSes):
1. Settings → **Recognise faces** with On-device AI **off**. **Expected:** "Needs On-device AI (just above)" and the tick-box cannot be ticked. Turn On-device AI on.
2. Tick **Recognise faces**. **Expected:** if the models are not installed, "Downloading the face models: … of 39 MB" with Cancel, then the box stays ticked. The status says "0 of N photos searched; no faces yet. On the graphics card (DirectML)" (macOS: Core ML).
3. Press **Search all N photos**. **Expected:** "Searching N photos…", a **Stop** button, and the counts going up every few seconds ("F faces in P of S photos searched (N photos in all); W waiting"). Photos without a thumbnail get one first. The app stays usable; on battery it pauses if Settings says so.
4. Press **Stop**. **Expected:** "Stopped."; the counts stay. Press **Search all** again. **Expected:** it continues with the photos not searched yet (it does not search the done ones again).
5. With the app closed, in a terminal: `keepsake ai faces status`. **Expected:** the model paths and the same counts. `keepsake ai faces scan` searches the rest from the terminal and ends with "Searched … photo(s); … face(s) in … photo(s) so far."
6. Press **Delete all face data…**. **Expected:** "Forget F faces and 0 people? … This cannot be undone." with **Delete all face data** (red) and **Cancel**. Cancel: nothing changes. Delete: "All face data was deleted." and "0 of N photos searched".
7. Untick **Recognise faces**, then **Delete the downloaded face models**. **Expected:** the two model files are gone from the cache folder (`%LOCALAPPDATA%\keepsake\models\` or `~/Library/Caches/keepsake/models/`); ticking again downloads them again.
8. Throughout: originals are not changed (their modified dates stay), and no network traffic other than the one-time model download.

---

## Faces, step 1: the face models (ADR-040)

Nothing shows in the app yet: this step adds the face models and the code that finds and describes faces. Name and find comes in a later step.

Automated (run here; the model tests skip where the models are not installed, as in CI):
```
cargo test -p keepsake-core --lib ai::faces
cargo test -p keepsake-core --test face_tests -- --include-ignored corpus
```

Manual (both OSes):
1. Run `scripts\setup.ps1 -WithAi` (Windows) or `scripts/setup.sh --with-ai` (macOS). **Expected:** besides the SigLIP model, it downloads `face_detection_yunet_2023mar.onnx` (about 230 KB) into `vendor/models/yunet-2023mar/` and `face_recognition_sface_2021dec.onnx` (about 39 MB) into `vendor/models/sface-2021dec/`, and says the checksums matched. Run it again. **Expected:** "already present, skipping download" for each.
2. Change one byte of a face model file (or replace it with any small file) and run the setup again. **Expected:** the setup notices the checksum is wrong and downloads it again.
3. Run `cargo test -p keepsake-core --test face_tests -- --include-ignored --nocapture` with `KEEPSAKE_CORPUS` set. **Expected:** 4 tests pass and a line like "corpus: 49 photos read, 25 with faces, 56 faces; lowest self-match 0.939". Without the models, the tests print "skipping" and pass.
4. **macOS:** the same test reports the faces found with Core ML (the GPU test compares Core ML with the CPU and passes).

---

## Which AI tagged it, Tag with AI to All, and tags in the search bar (ADR-039)

The first start after this update upgrades the catalog (schema 12); it takes a moment and nothing visible changes.

Automated (run here and in CI):
```
cargo test -p keepsake-core --test ai_tests each_ai_is_recorded
cargo test -p keepsake-core --test catalog_tests hierarchical_tags_and_search
cargo test -p keepsake-core --test xmp_tests
cargo test -p keepsake-core --lib settings
cd app/ui; pnpm vitest run src/unit/tagSearch.test.ts
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/cloud.spec.ts e2e/mocked/ai.spec.ts
```

Manual (both OSes). You need API keys for **at least two** AIs in Settings → Tag with AI (cheapest models are fine).

### Tag with AI → All
1. Right-click one photo → **Tag with AI…**. Open the **AI** list. **Expected:** the AIs with a key, then **All (Claude, ChatGPT and Gemini)** (only the names with a key).
2. Pick **All**. **Expected:** the heading says "Tagging with Claude, ChatGPT and Gemini: …"; the text names each model, says "Each one tags them", and gives one cost "in all", charged by each company. Every AI's privacy note shows (OpenAI's 30 days, Gemini's billing note).
3. Press **Send**. **Expected:** the bar moves; at the end "Photos tagged: Claude 1 of 1, ChatGPT 1 of 1, Gemini 1 of 1." If one key is bad, that AI's count stays 0 and the problem starts with its name.
4. Right-click another photo → **Tag with AI…**. **Expected:** **All** is already picked. Remove all keys but one in Settings and try again. **Expected:** no AI list; that one AI is used.

### Which AI gave each tag (Inspector)
5. Select the photo from step 3. **Expected:** the Inspector's **Keywords** has each tag once. Under **AI tags** (labelled *On-device*) the on-device tags are unchanged. Below, **Tagged with AI** has one row per AI that tagged it (Claude, ChatGPT, Gemini), each with the keywords **that** AI gave. A keyword two AIs gave is in both rows.
6. Remove one of those keywords with its ✕ in **Keywords**. **Expected:** it disappears from every AI row too. Add it back by typing it. **Expected:** it is a keyword again but **not** in any AI row (you added it).
7. A photo you only tagged yourself, or tagged by AI before this update. **Expected:** no **Tagged with AI** section.
8. Check the sidecar survives: close the app, open the photo's `.xmp` next to it in a text editor. **Expected:** a `keepsake:AITagSources` list with `keepsake:Name` and `keepsake:By` (`claude`, `openai`, `gemini`). The original photo file's modified date did not change.

### Tags in the search bar
9. Click the search box and type the start of a tag you use, e.g. `bea`. **Expected:** a list under the box with matching tags and their counts (`# Beach (40)`), those starting with the letters first.
10. Click one. **Expected:** it becomes a chip "Beach ✕" in the search bar, the typed letters go, and the grid shows only items with that tag (same count as in the list).
11. Type another tag, press **↓** then **Enter**. **Expected:** a second chip; only items with **both** tags show (fewer or the same). A tag already chosen is not suggested again. A parent tag (e.g. `Travel`) also matches items with a tag below it (`Travel › Japan`).
12. Type words that are not a tag (part of a file name). **Expected:** they search names, comments and keywords, together with the chips.
13. With the box empty press **Backspace**. **Expected:** the last chip goes. Click ✕ on a chip. **Expected:** that one goes. **✕ Clear** removes all chips and filters.
14. **Esc** with the list open closes the list; Esc again clears the words.

---

## Tag with AI (Claude, ChatGPT or Gemini, for the photos you pick)

You need an API key from at least one: console.anthropic.com (Claude), platform.openai.com (ChatGPT), aistudio.google.com (Gemini; use a project with billing turned on). Each company charges for each photo; Claude Haiku 5.5, GPT-6 Luna and Gemini 3.5 Flash-Lite are the cheapest for trying it.

Automated (run in CI; local test runs are turned off on this computer):
```
cargo test -p keepsake-core --lib ai::cloud
cargo test -p keepsake-core --lib settings
cargo test -p keepsake-core --test ai_tests cloud refused each_provider
cargo test -p keepsake-platform secrets
cd app/ui; pnpm exec playwright test --project=mocked e2e/mocked/cloud.spec.ts
```

Manual (both OSes):
1. Open **Settings**. **Expected:** below On-device AI, a "Tag with AI" card with three sections: Claude (Anthropic), ChatGPT (OpenAI) and Gemini (Google). Each says "No API key is saved yet. Get one at …" and has a model list with the cost a photo: Claude Opus 5.5, GPT-6.1 Sol and Gemini 3.6 Flash are selected.
   - **Expected:** the ChatGPT section says OpenAI keeps photos up to 30 days to check for abuse; the Gemini section says to use a key from a project with billing.
2. In the ChatGPT section type `hello` and press **Save key**. **Expected:** a red message says it does not look like a ChatGPT API key. Paste a Claude key there. **Expected:** the same message. Paste your OpenAI key and save. **Expected:** the field empties and that section says "An API key is saved in this computer's credential store." The other sections still say no key.
   - **Windows:** Credential Manager → Windows Credentials. **Expected:** an entry for `openai-api-key` (and `claude-api-key` if you had one, which still works).
   - **macOS:** Keychain Access, search Keepsake. **Expected:** items with accounts `openai-api-key` and so on.
   - `config.toml` has `openai_model`, `gemini_model` and `cloud_provider`, but no key.
3. Save a Gemini key too (either kind: `AIza…`, or the newer `AQ.…` with dots). **Expected:** it is accepted. Change Gemini's model to **Gemini 3.5 Flash-Lite**, close and reopen Settings. **Expected:** still selected; the other providers' models did not change.
4. In the grid, right-click a photo of something recognisable. **Expected:** a menu with **Open** and **Tag with AI…**. Choose it. **Expected:** a window "Tagging with …" with an **AI** list showing only the providers with a key, e.g. "ChatGPT (GPT-6.1 Sol)" and "Gemini (Gemini 3.5 Flash-Lite)".
5. Pick **Gemini**. **Expected:** the heading says "Tagging with Gemini: …", the line says "Send 1 photo to Gemini 3.5 Flash-Lite to be tagged? It costs under 1¢, charged by Google.", and the billing note shows. Pick **ChatGPT**: the line says "charged by OpenAI" and the 30-days note shows. Nothing is sent yet.
6. Press **Send**. **Expected:** within about 10 seconds "1 of 1 photos tagged." The inspector shows new keywords (list tags, maybe some under AI); old ones are still there. No person is named.
7. Tag another photo. **Expected:** the AI list now starts at the one you used last (ChatGPT).
8. Tag the same photo again with the other AI. **Expected:** it finishes; keywords both gave appear once.
9. Select 3 photos, **Tag with AI…**, **Send**, then **Hide**: a small "ChatGPT · n%" (or Gemini) button stays in the corner. **Stop** on a larger selection: photos done keep their tags.
10. Open a photo in the viewer. **Expected:** the top bar has **Tag with AI**; it works as in step 4.
11. Remove all keys but one. **Tag with AI…**. **Expected:** no AI list, the one with a key is used. Remove the last key. **Expected:** "Add an API key for Claude, ChatGPT or Gemini in Settings first" with **Open Settings**.
12. Save a wrong key that still looks right (change its last letters) for Gemini and tag a photo with it. **Expected:** "0 of 1 photos tagged. 1 photo could not be: Gemini did not accept the API key: check it in Settings". Put the right key back.
13. Unplug the network and tag a photo. **Expected:** "could not reach ChatGPT: …" (or the AI chosen), retried after 30 s and 60 s; plug back in within a minute and it finishes.
14. Originals: a tagged photo's file is unchanged (size and modified time); the keywords are in its `.xmp` sidecar.
15. Claude still works as before (ADR-036): a Claude key saved before this change is still there and tags photos.

## Helpers end with the app

Automated:
```
cargo test -p keepsake-core --test probe_tests shutdown
cargo test -p keepsake-platform job
```

Manual:
1. **Windows:** start Keepsake and browse a few photos, or import a card, so ExifTool starts. In Task Manager → Details, sort by name. **Expected:** one or two `exiftool.exe`. Close Keepsake with ✕. **Expected:** within about 5 s no `exiftool.exe`, `ffmpeg.exe` or Keepsake `msedgewebview2.exe` is left.
2. **Windows:** start Keepsake again and end `keepsake-app.exe` in Task Manager (End task), as a crash would. **Expected:** its `exiftool.exe` disappears at once too.
3. **Windows:** right-click a photo → Open in → an app (or Show in Explorer), then close Keepsake. **Expected:** the opened app and the Explorer window stay open.
4. **Windows:** run the installer over an installed Keepsake after using it and closing it. **Expected:** no "Error opening file for writing … exiftool.exe".
5. **macOS:** start Keepsake, browse some photos, quit it (⌘Q). In Activity Monitor search "exiftool". **Expected:** nothing left after about 5 s.

## On-device AI: tags and same-day duplicates

Setup (once): `scripts\setup.ps1 -VendorOnly` (Windows) or `scripts/setup.sh` (macOS, Apple Silicon) installs ONNX Runtime into `vendor/onnxruntime/`. Add `-WithAi` / `--with-ai` to get the model too (372 MB) for the automated model tests; the app downloads its own copy when you turn AI on.

Automated:
```
cargo test -p keepsake-core --lib ai::
cargo test -p keepsake-core --test ai_tests
cd app/ui; pnpm test; pnpm exec playwright test --project=mocked e2e/mocked/ai.spec.ts
```
Without the model, the three `ai_tests` that run it print "skipping" and pass.

Manual (both OSes), with a library that has some bursts or repeated shots:
1. Open **Settings**. **Expected:** an "On-device AI" card says "Off." and that turning it on downloads the model once (371.8 MB).
2. Tick **Tag photos and find duplicates**. **Expected:** a progress bar counts up to 371.8 MB. Afterwards the card says "Starting…", then "Ready, on the graphics card (DirectML). 0 items analysed so far." Nothing is analysed yet: it waits until you ask (step 4). On a Mac it says CoreML; without a usable GPU it says processor (CPU). The model is in `%LOCALAPPDATA%\keepsake\models\siglip2-b16-224\` (Windows) or `~/Library/Caches/keepsake/models/siglip2-b16-224/` (macOS). Nothing is written next to your photos.
3. Start the download again on a fresh profile and press **Cancel**. **Expected:** the bar goes away, AI stays off, and no `vision_model.part` is left in that folder.
4. In the sidebar's calendar tree (By date), right-click a day with a burst of RAW photos (or select it and press the Menu key or Shift+F10). **Expected:** the menu has **Show**, **Find duplicates** and **Tag photos**. Choose **Find duplicates**. **Expected:**
   - Duplicates opens as "Duplicates · Sat 4 July 2026" (that day).
   - It shows "Comparing: n of m done…", counting up every few seconds, then "m of m RAW photos compared." Only RAW photos are counted. No AI tags are given. For a day of a few hundred photos with thumbnails, that takes well under a minute.
   - Its groups appear. Only that day was analysed: `keepsake ai status` shows that day's count, not the whole library.
   - The same works on a month or a year (longer).
   - With AI off, the menu says to turn it on in Settings first.
   - Thumbnails missing for that day are made first. AI work pauses on battery and during a card import.
5. Right-click the same day and choose **Tag photos**. **Expected:** the menu closes at once, the library shows that day, and the progress window opens in the bottom-right corner: "Tagging Sat 4 July 2026", "Getting ready…" (a few seconds on a USB drive), then a progress bar with "n of m done…", then "m of m photos tagged." and **Close**. It has **Stop** and **Hide**, as for a folder (step 16). A photo of a person, baby or child gets **People** (and Baby, Child or Portrait as fits). Photos tagged by the previous build are tagged again, quickly. Photos already compared need no new analysis, so it is quick. Select one photo. **Expected:** the inspector shows **AI tags** under Keywords (dotted chips, e.g. "Beach", "People"); hover shows how sure it is.
6. Type one of those tags in the search box. **Expected:** the photo is found.
7. Press ✕ on an AI tag. **Expected:** it goes. Run `keepsake ai retag`, or wait for the photo to be analysed again. **Expected:** it does not come back. Press ✓ on another. **Expected:** it moves to Keywords.
8. On the Duplicates screen, press **All analysed dates** (or open Duplicates from the sidebar). **Expected:** every analysed day with groups, newest first, each with "n of m" left to decide. Only RAW photos are grouped: a JPEG-only photo, including an edited JPEG with the same name as a RAW (e.g. `Edits\DSC001.JPG` next to `DSC001.ARW`), never appears in a group. A day shows its groups: near-identical shots, the suggested one ("Suggested", best rated, else earliest) outlined. The others say "96% alike" or "Same picture".
9. Click a photo in a group. **Expected:** it says "Kept" and the others "Not kept"; the day's count drops by one.
10. Click in the groups area and use the keys: arrows move, **K** keeps the focused photo, **N** marks the group "Not duplicates" (it goes away), and **U** undoes a group's decision.
11. Go to **All items** and tick **Hide duplicates** in the toolbar. **Expected:** the item count drops by the number of "not kept" photos; untick to see them again.
12. Check the originals: in Explorer / Finder their modified dates and sizes are unchanged and none was moved or deleted. Only the library's XMP sidecars changed (they now hold `keepsake:DuplicateChoice` / `keepsake:AITagsRejected`).
13. Untick **Tag photos and find duplicates**, then press **Delete the downloaded model**. **Expected:** the model file is gone; AI tags and your keeper choices stay. Duplicates now says the AI is off, with a button to Settings.
14. In the toolbar, open the **Tag** list (after Lens). **Expected:** "Any tag", then every keyword and AI tag with its count, most used first (e.g. "People (412)"). Choose one. **Expected:** only items with that tag show, and the count in the status bar drops. Press **✕ Clear**. **Expected:** the list is back on "Any tag" and every item shows. On both OSes.
15. Tag a day whose photos have few obvious subjects (a building, the moon, flowers). **Expected:** nearly every photo gets one or two tags; hover shows they are less sure. ✕ removes a wrong one for good.
16. In the sidebar choose **By folder**, open a drive, and right-click a year folder. **Expected:** the menu has Show, Scan again, **Find duplicates** and **Tag photos**. Choose **Tag photos**. **Expected:** the menu closes, and a window in the bottom-right corner reads "Tagging <drive> › <year>", then "Getting ready…". Then a progress bar and "n of m done…" count up every 2 s. The library can still be used.
    - Press **Hide**. **Expected:** the window goes and a small "Tagging · 40%" button stays in the corner; click it to bring the window back.
    - Press **Stop**. **Expected:** "Stopped: n of m done. What was done stays." Run Tag photos again on the same folder. **Expected:** it carries on from there.
    - Let one finish. **Expected:** "m of m photos tagged." and a **Close** button. With **Find duplicates** it shows "m of m RAW photos compared." and **Show duplicates**, which opens the Duplicates screen.
    - Speed: tagging a folder of a few hundred photos that already have thumbnails takes minutes, not an hour, even on the USB drive. On both OSes.
17. Check one picture's tags from a terminal: `keepsake ai explain "C:\Photos\photo.jpg"` (on a Mac, `keepsake ai explain ~/Pictures/photo.jpg`). **Expected:** "Tags given: …", then the 15 best tags with their scores. A photo of a person lists People (or Portrait, Baby, Child) near the top.
18. The app icon: after installing, look at the Start menu entry, the desktop shortcut, the taskbar while Keepsake runs, and the installer file itself. **Expected:** each shows a dark camera on an orange rounded square, not a blank square. On macOS, the Dock and Finder show the same icon.
19. Windows: run `scripts\keepsake.bat`. **Expected:** after "Repository: …" it prints "Getting the latest changes..." and git's result ("Already up to date." or the files it updated), then starts the app. Change a file in the repository and run it again. **Expected:** "You have changed files here: not updating, using them as they are." Unplug the network. **Expected:** "Could not update (offline, or the branch moved); using the copy you have.", and the app still starts.
20. Windows only: run the installed app (not from source) and turn AI on. **Expected:** it works without `vendor/`, because ONNX Runtime and DirectML are in the app's `onnxruntime\` folder. Their licences are in `licenses\`.

macOS notes: CoreML is tried first, then the CPU. The installer does not bundle ONNX Runtime yet (no macOS app bundle of the sidecars), so on a Mac test from source.

---

## Selecting many items to edit

Automated:
```
cargo test -p keepsake-core --test selection_summary_tests
cd app/ui; pnpm test; pnpm exec playwright test --project=mocked e2e/mocked/multi-select.spec.ts
```

Manual (both OSes; on macOS read Ctrl as ⌘), in the grid with at least a dozen photos:
1. Point at a thumbnail. **Expected:** a round tick-box appears at its top right.
2. Click one photo, then click the tick-boxes of two others. **Expected:** all three are selected (blue border, filled tick), the status bar says "3 selected", and the inspector says "3 items selected — every edit below applies to all of them".
3. Click the tick-box of one of them again. **Expected:** it leaves the selection ("2 selected").
4. Click **Select** in the toolbar (it turns to "✓ Selecting" and every tile shows its tick-box). Click three tiles with no keys held. **Expected:** each click adds a tile; clicking a selected tile removes it. **All** selects everything shown, **None** clears it.
5. Press Esc in the grid. **Expected:** the selection clears and Select mode turns off.
6. Press the mouse on a thumbnail and drag across several rows. **Expected:** a blue rectangle follows the mouse and every tile it touches is selected; on release the rectangle goes. Drag near the bottom edge: the grid scrolls and keeps selecting.
7. Hold Ctrl and drag a second rectangle elsewhere. **Expected:** it adds to the first selection. Click in an empty gap between tiles: the selection clears.
8. Select three photos and click 4 stars in the inspector. **Expected:** all three show 4 stars on their tiles.
9. Type a keyword (e.g. `Places|Lake`) and press Enter. Type a comment and click elsewhere. **Expected:** each of the three photos, selected alone, shows the keyword and the comment.
10. Add a fourth photo (its tick-box). **Expected:** the inspector shows "Mixed ratings" (if its rating differs), the keyword chip reads "Places|Lake (3 of 4)" with a dashed border, and the comment box says "Different comments…" if its comment differs. Click **+** on the chip. **Expected:** the chip loses "(3 of 4)": all four have it.
11. Check that no original file changed: their modified dates in Explorer / Finder are the same as before; only the XMP sidecars in the library changed.

---

## Faster thumbnails on a network drive

Automated:
```
cargo test -p keepsake-core --test render_tests built_in
cargo test -p keepsake-core --test render_tests fingerprints_wait
$env:KEEPSAKE_CORPUS = "C:\path\to\corpus"
cargo test -p keepsake-core --test corpus_tests -- --include-ignored corpus_jpeg
```

Manual (both OSes), with a library on a network drive or a slow USB disk and many items without thumbnails:
1. Before starting the new build, note the rate: run `keepsake renders status` twice, a minute or two apart, and compare the "thumbnails/previews: … done" numbers.
2. Close Keepsake, start the new build, wait two minutes, and measure the same way. **Expected:** more thumbnails a minute than before.
3. Run `keepsake renders --json status` and look at `fingerprint` under `by_kind`. **Expected:** its `done` number stays the same while thumbnails are being made, and goes up once they are all done.
4. Scroll the grid to camera JPEGs (straight from a Sony camera). **Expected:** their thumbnails look right and are the right way up, including photos taken in portrait.
5. Open one of them in the viewer. **Expected:** the full picture appears sharp (it is made from the whole file), and zooming to 100% shows full detail.

---

## Report rows open their photos

Automated:
```
cargo test -p keepsake-core --test report_tests every_report_row
cd app/ui; pnpm test; pnpm test:e2e report
```

Manual (both OSes):
1. Open **Report** in the sidebar. **Expected:** the name in each row (a year, a camera…) is a link in the accent colour; hovering it says how many items it shows.
2. On **Year**, click a year. **Expected:** the grid shows that year's photos and videos; the heading reads **Report › Year 2024**, and the item count in the status bar equals the row's **Items**.
3. Click **Report** in the heading. **Expected:** the report comes back on the **Year** table.
4. Repeat with a month, a day, a camera, a lens, a file type (for example ARW) and a drive. **Expected:** each time the count equals the row's **Items**. A drive that is unplugged still shows its items (with cached thumbnails).
5. If the report has an **Unknown** row (date, camera or lens), click it. **Expected:** only items without a date (or without a camera, or lens) show.
6. Two cameras whose names overlap (for example ILCE-7 and ILCE-7M4): click one. **Expected:** only that camera's items show.
7. Set a filter in the toolbar (type Videos, some words), open the report and click a row. **Expected:** the filters are cleared, and the count matches the row.

---

## A full cache keeps the thumbnails

Automated:
```
cargo test -p keepsake-core --test render_tests eviction
cargo test -p keepsake-core --test render_tests a_full_cache
cargo test -p keepsake-core --test catalog_tests opening_a_library_catalog
cd app/ui; pnpm test:e2e viewer
```

Manual (both OSes), with a large library whose cache is full (Settings shows the cache use against its limit):
1. Start Keepsake. **Expected:** the window and the grid come up within a few seconds, and the sidebar's **By folder** tree lists the folders.
2. Scroll the grid to the newest photos and wait a minute. **Expected:** their thumbnails show and stay; they do not disappear and come back.
3. Open a photo that has not been opened before (double-click). **Expected:** the picture appears within a few seconds (its preview is made right away). Open a video that has not been played. **Expected:** it plays after a short wait.
4. On Settings, the cache use stays at or under its limit. **Expected:** it settles near 90% of the limit or lower rather than sitting exactly at it.
5. Raise the cache limit in Settings (for example to 100 GB), wait a while. **Expected:** previews are made in the background again (the cache use grows past the old limit).
6. Open the log folder (Settings → Open log folder) and look at the newest log. **Expected:** "slow catalog write" lines are rare, not one every minute or two.

---

## Scan again one folder (right-click)

Automated:
```
cargo test -p keepsake-core --test add_folder_tests subfolder
cd app/ui; pnpm test:e2e folder-tree
```

Manual (both OSes):
1. In the sidebar choose **By folder**, open an added folder (on Windows for example `Videos` on `Z:`), and right-click one of its sub-folders. **Expected:** a menu with **Show** and **Scan again**.
2. Add a new photo to that sub-folder on disk, delete one from it, and also add a photo to a *different* sub-folder. Then choose **Scan again** on the first sub-folder. **Expected:** the Folders screen opens with "Scanning a folder…" and then "Scanned <name>: N items". The new photo is in the library and the deleted one is gone. The photo added to the other sub-folder is *not* in the library yet. Ratings on the scanned sub-folder's photos are unchanged.
3. Right-click the added folder itself (the top of its tree) and choose **Scan again**. **Expected:** the whole folder is read, and the photo in the other sub-folder comes in.
4. Right-click a folder on a drive that is not connected. **Expected:** Scan again is greyed out, and the menu says the drive is not connected.
5. With the keyboard, move to a folder with the arrow keys and press the Menu key (Windows) or Shift+F10 (both OSes). **Expected:** the menu opens on its first item; ↑ ↓ move, Enter chooses, and Escape closes it and returns to the folder.
6. Start a backup, and while it runs choose Scan again on a folder. **Expected:** the menu says another job is already running, and nothing starts.
7. Nothing inside the added folder is changed by any of this: no files are written there.

---

## Previous and next in the viewer

Automated:
```
cd app/ui; pnpm test:e2e viewer
```

Manual (both OSes):
1. Double-click a photo in the grid. **Expected:** large ‹ and › buttons sit on the left and right edges of the picture, and brighten when the mouse is over the picture.
2. Click ›, then ‹. **Expected:** the next and then the previous item shows in the same viewer; the position at the top ("4 of 50") changes, and the viewer does not close.
3. Go to the first item. **Expected:** ‹ is hidden. On the last item, › is hidden.
4. After clicking a button, press → and ←. **Expected:** they step too.
5. Select three items (Ctrl-click on Windows, ⌘-click on macOS), press Enter, and use ‹ ›. **Expected:** only those three are shown.
6. Open a video. **Expected:** the buttons are there too, and do not cover the play bar.
7. Zoom a photo in (Z). **Expected:** the arrow keys pan the picture, and the edge buttons still step to the next item.

---

## No "database is locked" during a backlog

Automated:
```
cargo test -p keepsake-core --lib catalog::error
cargo test -p keepsake-core --test fingerprint_tests large_backlog
```

Manual (both OSes; best with the library on a USB hard disk or other slow drive):
1. Start Keepsake with a large library that still has thumbnails or fingerprints to make (the status bar shows work queued), then click **Scan again** on a folder in **Folders**.
2. Scroll the grid and open items while the scan and background work run, for a few minutes.
3. **Expected:** no "database is locked" message, and thumbnails keep appearing. A slow drive may make things wait briefly, but nothing fails.
4. Open the log folder (**Settings → Open log folder**). **Expected:** no `database is locked` lines. Any `slow catalog write` lines name the code that held the catalog; please send them along.

---

## Older video types in added folders

Automated:
```
cargo test -p keepsake-core --test add_folder_tests older_home_video_types
```

Manual (both OSes):
1. Open **Folders** in the sidebar and click **Scan again** next to `Videos` (on Windows `Z:ideos`, a NAS share); on macOS add a folder holding `.mpg`, `.vob` or `.wmv` files.
2. **Expected:** the count grows from 33 to about 300; `.mpg`, `.mpeg` and DVD `.VOB` clips appear as videos with thumbnails and play in the viewer; files in subfolders (for example `Cancun_2009`) are there too.
3. **Expected:** DVD `.IFO`/`.BUP` files, `Thumbs.db` and the hidden `.metadata` folder are not items. A few broken files (for example `SalehKetab_trial_0.mp4`, which has no `moov` atom) show without a thumbnail, as before.

---

## Start-up while the library opens

Automated:
```
cargo test -p keepsake-app state::tests
cd app/ui; pnpm test:e2e opening
```

Manual (both OSes):
1. Start Keepsake normally. **Expected:** the library appears within a few seconds, as before.
2. To see a slow open, use a library on a slow drive (a USB hard drive or network folder) the first time after a catalog upgrade, or a large library on any drive. **Expected:** the window draws at once with **Opening your library…**; after about 3 s it adds that the first start after an update can take a minute; then the library appears. The window can be moved and resized meanwhile and is never shown as *Not responding* (Windows) or with a spinning cursor (macOS).
3. Close Keepsake while it says Opening, then start it again. **Expected:** it opens normally (an interrupted upgrade is redone).

---

## Library report (Tools → Report)

Automated:
```
cargo test -p keepsake-core --test report_tests
cargo test -p keepsake-cli --test cli_tests report
cd app/ui; pnpm test; pnpm exec playwright test e2e/mocked/report.spec.ts --project=mocked
```
**Expected:** all pass.

The first start after this change upgrades the catalog to schema v8 (it adds each item's file count and size). This happens once and takes about 15 seconds for 300,000 items; the window may wait that long on that first start.

1. In the sidebar under **Tools**, click **Report**.
   **Expected:** within a second or two the screen shows Photos, Videos, Files and Size for the whole library, and a table by **Year**, newest first. Items with no date are one **Unknown** row at the bottom. Hovering a size shows the exact bytes.
2. Compare with what you know: the number of photos plus videos equals "N items" in the status bar of **All items** with no filters.
   **Expected:** they match. A RAW+JPEG pair is one photo, but its row's Files counts 2.
3. Click **Month**, **Day**, **Camera**, **Lens**, **File type** and **Drive** in turn.
   **Expected:** each shows its own table. Months read "June 2024", days "1 June 2024". Cameras and lenses are biggest first, with **Unknown** last (items without a camera or lens, e.g. added with `--no-probe`). File type shows `ARW`, `JPG`, `MP4` and so on, items only (Photos and Videos show —); a RAW+JPEG pair is counted under both. The footer row is the library total.
4. With a drive unplugged (e.g. the network drive off, or an external disk ejected), click **Refresh**.
   **Expected:** nothing changes in the totals: unplugged items still count. In **Drive**, that drive is listed with "(unplugged)".
5. If you have a backup (Tools → Backup), look at **Drive**.
   **Expected:** the backup drive is listed with its own files and size. The totals at the top are not doubled: a backed-up file counts once. The footer "All drives" adds every copy.
6. Click **Export to CSV…**, keep the suggested name (`Keepsake report <today>.csv`) and save it in Documents.
   **Expected:** "Saved to …" with the path. Opening the file in Excel (Windows) or Numbers (macOS) shows the columns Breakdown, Group, Photos, Videos, Items, Files, Bytes, Size, a Total row, then the Year, Month, Day, Camera, Lens, File type and Drive rows. Accented names read correctly.
7. Click **Export to CSV…** and cancel the dialog.
   **Expected:** nothing is written and no error is shown.
8. From a terminal: `keepsake report`, `keepsake report --by camera`, `keepsake report --by drive --csv report.csv`, `keepsake --json report`.
   **Expected:** a table with photos, videos, items, files and size per group and a Total line; `--csv` writes the file and says so; `--json` prints the whole report.
9. Check nothing was written to your photo folders.
   **Expected:** the report only reads the catalog; no file in a photo folder has a new modification time.

On **macOS**, the save dialog is the system sheet; on **Windows**, the standard Save As window. Everything else is the same.

---

## Adding a large folder: saved as it goes, carries on after a stop

Automated:
```
cargo test -p keepsake-core --test add_folder_batch_tests
cd app/ui; pnpm exec playwright test e2e/mocked/folders.spec.ts --project=mocked
```
**Expected:** all pass.

Use a big folder (thousands of photos). A network drive is the best test, e.g. `2010` on the MyCloud drive; on macOS a folder on a NAS share or an external disk.

1. Open **Folders**, type or pick the folder, and click **Add**.
   **Expected:**
   - within a few seconds the folder appears under "In the library" and in the sidebar's folder tree (By folder), even though the progress bar has only just started;
   - the line "N items in the library so far" grows by about 20 at a time;
   - the sidebar count for the folder grows as well; the grid shows the new photos every few seconds when nothing is selected.
2. Select a photo in the grid while the scan runs.
   **Expected:** the selection stays put (the grid does not jump); when the scan finishes, the grid shows everything.
3. Click **Stop** part way through.
   **Expected:** the screen says what was read so far is in the library; the folder and its items stay in the tree.
4. Click **Add** again for the same folder (or **Scan again** in its row).
   **Expected:** the count starts from where it stopped, the progress moves quickly over the files already saved, and it finishes with the full number of items. No item is listed twice.
5. Quit Keepsake while a scan runs, start it again, and add the folder again.
   **Expected:** the same as step 4: it carries on.
6. In the folder (outside Keepsake), delete one photo and add a new one, then **Scan again**.
   **Expected:** the deleted photo is gone from the library, the new one is there, and the scan is quick.
7. From a terminal: `keepsake add-folder <folder>`, press Ctrl+C part way, then run it again.
   **Expected:** the first run says what was read is in the library; the second finishes and its report counts the items not read again.
8. Add a very large folder with many Lightroom `.xmp` files (e.g. `2019` on the MyCloud drive).
   **Expected:** the progress shows "Listing files", then "Reading sidecars", and the first items appear within about a minute; the screen never sits still for minutes. Photos rated in Lightroom show those ratings. The whole folder is in within minutes to tens of minutes, not hours (only the start and end of each file is read).

---

## Full fingerprints are made in the background

Automated:
```
cargo test -p keepsake-core --test fingerprint_tests
cd app/ui; pnpm exec playwright test e2e/mocked/folders.spec.ts --project=mocked
```
**Expected:** all pass.

1. Open an existing library made before this change.
   **Expected:** it opens as before; every folder already in it shows no "Fingerprinting" line (its files were read in full when added).
2. Add a big folder (e.g. `2019` on the MyCloud drive; on macOS a NAS share or external disk).
   **Expected:** when the add finishes, its row under "In the library" says "Fingerprinting N files in the background", and N goes down every few seconds. Thumbnails keep appearing meanwhile. When N reaches 0 the line goes.
3. While it is fingerprinting, quit Keepsake and start it again.
   **Expected:** the line comes back with the count where it was, and keeps going down.
4. Unplug the drive (or disconnect the network share) while it is fingerprinting.
   **Expected:** the row says "N files to fingerprint when connected"; reconnect and it carries on within about ten minutes.
5. From a terminal: `keepsake verify` while some files are not fingerprinted yet.
   **Expected:** for that folder it says how many were checked by size and first and last MiB only; no problems are reported.
6. Back the library up to another drive (Backup screen) before fingerprinting finishes.
   **Expected:** the backup copies the folder's files without errors; those files then no longer count as waiting for a fingerprint.

---

## The viewer's information panel

Automated:
```
cd app/ui; pnpm exec playwright test e2e/mocked/viewer.spec.ts --project=mocked
cd app/ui; pnpm exec playwright test e2e/app/tools.spec.ts --project=app
```
**Expected:** all pass (the second is Windows only).

1. Open a photo in the viewer (double-click it) and click **ⓘ Info** at the top right.
   **Expected:**
   - a panel opens on the right; the picture shrinks to fit the space left, and is still whole and centred;
   - at the top: date and time (with seconds), camera, lens, exposure (e.g. "1/250 s · f/2.8"), ISO, focal length, dimensions, file size, and the location if the photo has GPS;
   - below: All metadata, grouped as in the inspector (Camera and image, Exposure, maker notes, File…).
2. Type "iso" in the panel's filter.
   **Expected:** only ISO tags stay; the viewer does not move to another photo or close while you type.
3. Click outside the filter (on the picture's dark edge), then press → and ←.
   **Expected:** the next and previous items are shown, and the panel updates for each one.
4. With the panel open, press Z, use the zoom slider, drag the picture, then click Fit.
   **Expected:** zoom works as before; at 100% the picture zooms around the middle of the area beside the panel; Fit shows the whole picture beside the panel, not under it.
5. Press **I**.
   **Expected:** the panel closes and the picture grows back to the full width. Press I again: it opens.
6. Open a RAW + JPEG pair and press R.
   **Expected:** the panel says "The RAW file" and shows the RAW's tags (e.g. a different file name ending in .ARW); R again goes back to the JPEG.
7. Open a video clip.
   **Expected:** the panel shows duration, frame rate and dimensions, and no exposure line; playback keys (Space, `,` `.`, J L) still work.
8. Close the app with the panel open, start it again and open the viewer.
   **Expected:** the panel is open. Close it, restart: it stays closed.
9. Unplug the drive with some photos (or pick an item marked as offline) and view it.
   **Expected:** the panel shows the catalog's date, camera and lens, and says the drive is not connected; no tag list.
10. On **macOS**, repeat steps 1, 4 and 5 with a Retina display.
    **Expected:** the same; Fit's percentage is smaller with the panel open when the picture is limited by its width.

---

## The calendar shows only months and days with pictures

Automated:
```
cd app/ui; pnpm exec playwright test e2e/mocked/library.spec.ts --project=mocked
```
**Expected:** all pass.

1. Open Calendar view (Ctrl+1) and click a year in which you took pictures in only some months.
   **Expected:**
   - only the months with pictures are shown, in order (e.g. March, June, December), each with its count and a cover;
   - no greyed-out empty months.
2. Click a month.
   **Expected:**
   - only the days with pictures are shown, in order, each with its count and a cover;
   - no Mo–Su headings and no blank or greyed-out days;
   - each day reads its weekday and number, e.g. "Sat 14" (or "14 Sat", depending on your language settings), and the weekday is correct.
3. Use the arrow keys to move between cells, Enter to open, Backspace to go up.
   **Expected:** focus moves only between the cells shown; Enter on a day opens that day's grid with the count shown on the cell.
4. Set a filter (e.g. 4 stars or more), then go back to the calendar.
   **Expected:** months and days with no matching items disappear.
5. Compare a day in the sidebar's calendar tree with the same day in the calendar.
   **Expected:** the same label (e.g. "Sat 14").

---

## Faster zoom in the viewer

Automated:
```
cd app/ui; pnpm exec playwright test e2e/mocked/viewer.spec.ts --project=mocked
cd app/ui; pnpm exec playwright test e2e/app/zoom-perf.spec.ts --project=app
```
**Expected:** all pass (the second is Windows-only and needs the debug app built; it prints a timing table).

Use a large camera JPEG (20 MP or more) on a plugged-in drive.

1. Open the photo in the viewer and wait one second without touching anything.
   **Expected:** no "Loading full size…" note appears; the picture may get slightly sharper as the full size replaces the preview.
2. Press **Z**.
   **Expected:** 100% at once, with no wait and no note.
3. Turn the mouse wheel quickly up and down over a detail.
   **Expected:** the zoom keeps up smoothly; the detail stays under the pointer; no stutter or white flash.
4. Drag the zoom slider end to end quickly.
   **Expected:** the picture follows the slider smoothly.
5. Zoom in and drag the picture to a corner, then further.
   **Expected:** it stops at the picture's edge; no empty gap opens beside it. Zoomed out below the window size, it sits centred.
6. Open a photo shot in portrait (camera turned).
   **Expected:** upright at Fit and at 100%.
7. Open a photo on an unplugged drive.
   **Expected:** the preview shows with the offline note; zoom enlarges the preview; nothing hangs.
8. Check the original files' modified time in Explorer / Finder before and after.
   **Expected:** unchanged.

---

## Thumbnail sizes in the grid

Automated:
```
cd app/ui; pnpm exec playwright test e2e/mocked/thumb-size.spec.ts --project=mocked
```
**Expected:** all pass.

1. Open Grid view (Ctrl+2). At the right of the toolbar, next to Calendar | Grid | Details, is "Thumbnails" with three buttons: **Small**, **Medium** and **Large**, each with a square icon.
   **Expected:** Medium is highlighted.
2. Click the large one.
   **Expected:**
   - fewer, bigger tiles (about 280 px);
   - the pictures are sharp, not blurry (they use the 1024 px thumbnails; tiles whose 1024 px thumbnail is not made yet show the small one until it is).
3. Click the small one.
   **Expected:** many small tiles (about 120 px).
4. Click a tile, press **+** twice, then **−** twice.
   **Expected:**
   - the size goes up to Large and back down to Small;
   - the selected tile stays on screen;
   - nothing is rated.
5. Restart Keepsake.
   **Expected:** the grid keeps the last size.
6. Switch to Details (Ctrl+3) or Calendar (Ctrl+1).
   **Expected:** the size switch is not shown.

---

## The zoom slider in the viewer

Automated:
```
cd app/ui; pnpm exec playwright test e2e/mocked/viewer.spec.ts --project=mocked
```
**Expected:** all pass.

1. Open a photo in the viewer (Enter or double-click).
   **Expected:** under the picture, a bar with **Fit**, **−**, a slider, **+**, **100%**, and "Fit".
2. Drag the slider to the right.
   **Expected:**
   - the picture grows from the middle of the window;
   - if you drag within half a second of opening, "Loading full size…" may show briefly (a RAW: "Decoding the RAW…"); after that, no note;
   - the level reads a percentage, up to 400% at the end.
3. Drag the picture, or use the arrow keys.
   **Expected:** it pans; you stay on the same photo.
4. Click **100%**.
   **Expected:** one picture pixel per screen pixel (fine detail is crisp).
5. Click **Fit**.
   **Expected:**
   - the whole picture fits the window;
   - the level reads e.g. "Fit (23%)".
6. Press **+** a few times, then **−**.
   **Expected:** it zooms in and out in steps.
7. Point at a detail and turn the mouse wheel up.
   **Expected:** it zooms in on that detail, which stays under the pointer. Wheel down goes back to Fit.
8. Press **Z**, then Z again.
   **Expected:** 100%, then Fit. A click on the picture does the same.
9. Tab to the slider and press → and ←.
   **Expected:** the zoom changes; it does not move to another photo.
10. Open a video.
    **Expected:** no zoom bar; the playback controls are as before.

---

## Every card imports by itself

Automated:
```
cargo test -p keepsake-core --test auto_import_tests
cargo test -p keepsake-core --lib -- template settings
cd app/ui; pnpm test; pnpm exec playwright test e2e/mocked/auto-import.spec.ts --project=mocked
```
**Expected:** all pass.

1. Open **Settings → When a card is inserted**.
   **Expected:**
   - **Copy new photos and videos automatically** is selected;
   - **Copy to** is `E:\Pictures`;
   - **Folders** is Year › Month › Day;
   - the example reads "A photo taken today goes to E:\Pictures\2026\October\2026-10-30\A7400123.ARW" (today's date).
2. Insert a camera card with a few new photos.
   **Expected:**
   - the Import window opens and says "Importing new items automatically to E:\Pictures, in folders by year, month and day";
   - it starts by itself, with no clicks;
   - only new items are copied; items already in the library are left on the card;
   - it ends with "Copied N items to E:\Pictures" and "NOT safe to format" (one copy only);
   - "Closing in 5 s…" counts down and the window closes by itself;
   - **Keep open** stops the countdown;
   - if anything failed, or you pressed Stop, it stays open.
3. In Explorer, open `E:\Pictures\<year>\<Month>\<year-month-day>\`.
   **Expected:**
   - the photos are there; any missing year, month or day folders were made;
   - no `.xmp` files appear next to them.
4. In Keepsake, open **By folder → Pictures → <year> → <Month>**.
   **Expected:**
   - the new day's folder, with its count;
   - the calendar shows that day.
5. Remove the card and insert it again.
   **Expected:** the window opens with nothing new to copy ("everything is already in your library"), or does not open at all.
6. Disconnect E: (or set Copy to a missing drive, e.g. `Z:\Pictures`), then insert a card.
   **Expected:** "Not imported automatically: destination … does not exist". Nothing is copied.
7. Choose **Open the import window, and let me choose** and save.
   **Expected:** the next card opens the window without starting.
8. Check the card in Explorer afterwards.
   **Expected:** nothing on it was changed or deleted.

---

## The sidebar tree by folder

Automated:
```
cargo test -p keepsake-core --test folder_tree_tests
cd app/ui; pnpm test; pnpm exec playwright test e2e/mocked/folder-tree.spec.ts --project=mocked
```
**Expected:** all pass.

1. Under **Library** in the sidebar, click **By folder**.
   **Expected:**
   - the calendar tree is replaced by your folders (e.g. **Pictures**) with their counts and connected dot;
   - the separate Volumes list is gone.
2. Click **Pictures**.
   **Expected:**
   - the grid shows everything in it;
   - its folders appear below (2025, 2026, Edited JPEG…), each with a count.
3. Click **2025**, then **May**.
   **Expected:**
   - the heading reads "Pictures › 2025 › May";
   - the status bar's count matches the tree;
   - the grid holds only that folder and its sub-folders.
4. Click only the ▸ arrow of another folder.
   **Expected:** it opens or closes; the grid does not change.
5. Set Type to Video.
   **Expected:** the counts change; folders without videos disappear.
6. Restart Keepsake.
   **Expected:** the sidebar is still **By folder**.
7. Click **By date**.
   **Expected:** the calendar tree and the Volumes list are back.
8. Keyboard: Tab to the sidebar and ↓ to Pictures.
   - → opens it; → again goes to its first folder;
   - ← goes back up; Enter shows it.

---

## All metadata in the inspector

Automated:
```
cargo test -p keepsake-core --lib meta_tests
cargo test -p keepsake-core --test probe_tests every_tag
cd app/ui; pnpm test; pnpm exec playwright test e2e/mocked/metadata.spec.ts --project=mocked
```
**Expected:** all pass.

1. Select an ARW photo. At the foot of the right-hand panel, click **All metadata**.
   **Expected:**
   - within about a second: "All metadata (300 or so)";
   - groups in this order:
     - Camera and image (IFD0)
     - Exposure (EXIF)
     - Sony maker notes
     - Computed by ExifTool
     - the file's inner structure (IFD1, SubIFD, SR2…)
     - File
     - System
   - values match the camera, e.g. Exposure Time 1/250, ISO 1600, Lens ID Sigma 24-70mm F2.8 DG DN | A.
2. Type `iso` in the filter.
   **Expected:** only tags whose name or value contains "iso". Clear it.
3. Click **Copy** and paste into Notepad (macOS: TextEdit).
   **Expected:** the file name, then `[Group]` blocks with `Name: value` lines.
4. Select another photo.
   **Expected:** the section stays open and shows that photo's tags. It is still open after restarting Keepsake.
5. Select a RAW + JPEG pair.
   **Expected:**
   - JPEG and RAW buttons;
   - RAW shows the ARW's tags, with many more maker notes.
6. Select an item on an unplugged drive.
   **Expected:** "Connect the drive with this item to read its metadata."
7. Check the file afterwards.
   **Expected:** its modified time and size are unchanged.

---

## Calendar tree in the sidebar

Automated: `cd app/ui; pnpm exec playwright test e2e/mocked/calendar-tree.spec.ts --project=mocked`.
**Expected:** passes.

1. Look at the sidebar under Library.
   **Expected:** **Calendar ▾** with every year that has items, each with its count, and "No date" if some items have no date.
2. Click a year.
   **Expected:**
   - the main area shows its months;
   - the year opens in the tree, listing its months with counts;
   - the year is highlighted.
3. Click a month.
   **Expected:** the main area shows its days; the tree lists the days (e.g. "Sun 15") with counts.
4. Click a day.
   **Expected:** the grid of that day; the heading reads Calendar › year › month › day; the count matches the tree.
5. Click only the ▸ arrow of another year.
   **Expected:** it opens or closes in the tree; the main area does not change.
6. Move through the calendar view itself (Ctrl+1, then click a year, then a month).
   **Expected:** the tree opens to the same place.
7. Keyboard: Tab to the sidebar and ↓ to a year.
   - → opens it; → again goes to its first month;
   - ← goes back to the year; ← again closes it;
   - Enter opens it in the main area.
8. Set a filter (e.g. Type: Video).
   **Expected:** the tree's counts change to match.

---

## Open in: Photoshop and Topaz Photo

Automated:
```
cargo test -p keepsake-core --lib settings
cargo test -p keepsake-app --lib
cd app/ui; pnpm exec playwright test e2e/mocked/open-in.spec.ts e2e/mocked/a11y.spec.ts --project=mocked
```
**Expected:** all pass.

1. **Settings → Open in.** Add a row:
   - types `arw, jpg, dng`;
   - Browse… to `C:\Program Files\Adobe\Adobe Photoshop 2026\Photoshop.exe` (macOS: `Adobe Photoshop 2026.app`).

   Then add a second row: the same types, with `C:\Program Files\Topaz Labs LLC\Topaz Photo\Topaz Photo.exe` (macOS: `Topaz Photo.app`). Click **Save**.
   **Expected:**
   - one row per type and application;
   - the first row of each type shows "(Ctrl+O)";
   - `config.toml` has `arw = ['…Photoshop.exe', '…Topaz Photo.exe']`.
2. Select a JPEG or ARW and click **Open in… ▾** in the right-hand panel.
   **Expected:**
   - the menu lists Photoshop (marked Ctrl+O), Topaz Photo and System default;
   - the first entry has focus.
3. Press ↓ then Enter.
   **Expected:**
   - Topaz Photo opens the file;
   - the panel says "Opened with Topaz Photo";
   - focus is back on the button.
4. Press **Ctrl+O** (macOS: Cmd+O).
   **Expected:** Photoshop opens the file.
5. Open the viewer (Enter), click **Open in… ▾**, then press Escape.
   **Expected:** the menu closes and the viewer stays open.
6. Pick **Photoshop** from the viewer's menu.
   **Expected:** it opens.
7. On a RAW + JPEG pair, press R (to show the RAW), then use Open in.
   **Expected:** the ARW is opened.
8. Select a video and open the menu.
   **Expected:** only System default (unless an app is set for mp4).

---

## Add a folder in place

## A. Automated tests

```
cargo test -p keepsake-core --test add_folder_tests
cargo test -p keepsake-cli --test cli_tests add_folder
cd app/ui; pnpm exec playwright test e2e/mocked/folders.spec.ts e2e/mocked/a11y.spec.ts --project=mocked
```
**Expected:** all pass.

---

## B. Add a folder of photos you already have (the app)

1. Before you start, note the folder's file count and size. Windows: right-click → Properties. macOS: Get Info.
2. In Keepsake, with an empty library, the grid says "Nothing here…" and shows **Add a folder…**. Click it.
   **Expected:** the **Folders** screen opens. Folders is also in the sidebar under Tools.
3. Click **Browse…**, pick the folder (e.g. `E:\Pictures\2025`) and click **Add folder**.
   **Expected:**
   - a progress bar with files, bytes and the file being read; then "Reading dates and cameras", then "Saving";
   - you can switch to other screens meanwhile;
   - at the end: "Added 2025: N items", "Nothing in the folder was changed", how many took ratings from `.xmp` files, and how many other files were left out.
4. Click **Show them**.
   **Expected:** the grid shows the folder's items, with dates and cameras. "2025" is in the sidebar under Volumes. Thumbnails appear over the next minutes.
5. Photos you rated in Lightroom show those stars.
6. Rate a photo and give it a label in Keepsake.
7. Check the folder again (as in step 1).
   **Expected:** the same file count and size. No new `.xmp` files appear next to your photos. Keepsake's sidecars are in the library folder, under `sidecars\`.

## C. Stop, scan again, overlaps

1. Add a large folder and click **Stop** partway.
   **Expected:** "Stopped. Nothing was added"; nothing new in the sidebar.
2. Copy a new photo into an added folder, then click **Scan again** next to it on the Folders screen.
   **Expected:** the count goes up by one. Earlier ratings are kept.
3. Try to add a folder **inside** one you added (e.g. `E:\Pictures\2025\January`).
   **Expected:** an error saying it is inside a folder already in the library. Nothing changes.
4. Try to add a folder that **holds** one you added (e.g. `E:\Pictures`).
   **Expected:** an error saying it holds a folder already in the library.

## D. A library made inside the photo folder

1. Create a library **in** a photo folder (Settings → Open another library → create, choosing e.g. `E:\Pictures\2025`). Then add that same folder.
   **Expected:**
   - only photos and videos are added: no `catalog.db`, `.json` or `sidecars` items;
   - after rating something, **Scan again** adds no extra items, and the rating stays.

## E. The command line

```
keepsake add-folder "E:\Pictures\2025"
```
**Expected:**
- a progress bar, then "Added 2025 (E:\Pictures\2025): N items, N files, N with Lightroom or Keepsake sidecars";
- Ctrl-C stops: "Stopped. Nothing was added";
- adding `E:\Pictures\2025\January` afterwards fails (exit code 1) with "already in the library".

## F. Accessibility

1. Keyboard only: Tab to the sidebar, arrow down to **Folders**, press Enter. Tab to the folder field, type a path and press Enter.
   **Expected:** the folder is added.
2. With a screen reader (Narrator / VoiceOver):
   - the folder field is announced as "Folder to add";
   - progress is announced as a status.
