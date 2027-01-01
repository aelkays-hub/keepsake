# Keepsake 0.23.0

Version 0.23.0 tells Flickr where your photos were taken, and keeps private places private. It has everything in 0.22.0. No schema change: 0.15.0 to 0.23.0 open the same library.

## New in 0.23.0

The Upload to Flickr window has three new options, ticked at first. Untick any you do not want.

- **Location as tags** adds the spot, place name, city, province or state, and country.
- **Location in the description** says where the photo was taken, with coordinates.
- **Show on Flickr's map** puts the photo on the map of its Flickr page. Flickr first asks you to choose who can see your locations. For photos you uploaded with Keepsake before, use **Put photos on the map** in Tools → Report → Flickr.

**Private places.** A photo from a private place shows only its city, province and country, and what you call the place, such as Home. To change what it is called, use **Edit…** in Tools → Place locations. Its coordinates, spot and address are not sent, and it is never put on the map.

## Fixed in 0.23.0

- **Location your camera saved:** it is taken out of the copy of a private place's photo that goes to Flickr. Earlier versions sent it. Your original is not changed.
- **Country, City, Place name and Spot** are simple drop-downs: pick a name and it is saved and stays in the box. Before, a picked spot could disappear, and a wrong one was hard to change.
- **A slash in a place or spot name**, such as Runway 23/5, is saved as a dash. Before, the name was refused without saying so. Any name that cannot be saved now says why.

If you make a place private after its photos are on Flickr's map, take them off the map on Flickr: Keepsake does not do that.

Original photos and videos are never changed.

# Keepsake 0.22.0

Version 0.22.0 makes your places easier to find, and puts photos at the exact spot within a place. It has everything in 0.21.0. No schema change: 0.15.0 to 0.22.0 open the same library.

## New in 0.22.0

- **Places by country and city.** Tools → Place locations lists your places by country, then city, then place name, each with how it stands.
- **Find a place:** type part of a name, city, country, address or spot, with or without its accents. **List by what to do next** brings back the lists of places to check, not found and so on.
- **Coordinates for spots.** In **Spots…**, paste coordinates beside a spot, such as a runway end at an airport. **Save** then puts its photos there instead of at the place's location. A location saved by the camera is kept, and a private place's spots stay out of the sidecar files.

## Fixed in 0.22.0

- **Edit… on a place:** changing its city moves only that place. The box that moves the city's other places too is no longer ticked at first.

If you go back to 0.21.0, do not click **Save** in Place locations there: it moves the photos of those spots to the place's location. Saving again in 0.22.0 moves them back.

Original photos and videos are never changed.

# Keepsake 0.21.0

Version 0.21.0 is about places: put photos on the map by their place name, and note the exact spot within a place. It also suggests Flickr groups when you upload. It has everything in 0.20.0. No schema change: 0.15.0 to 0.21.0 open the same library.

## New in 0.21.0

**Place locations**
- **Tools → Place locations** gives photos a location from the country, city and place name you gave them. Click **Look up places**, compare what was found with your own words, click **Accept**, then **Save**. Photos whose camera saved a location keep it.
- The lookup is free and uses OpenStreetMap: only the place names or addresses are sent, and only when you click.
- **Home stays private.** Places with "home" in their name are never looked up, and you can make any place private with **Edit…**. A private location stays in Keepsake: it is not written to sidecar files, and the place is not suggested as a Flickr tag.
- **Edit…** also gives a place an address, or a new name in every photo that uses it.
- **Confirm address…** is for an address OpenStreetMap does not know: say it is right, with coordinates if you have them.
- Click the number of photos beside a place to see them.

**Spots within a place**
- **Spots…** lists the spots within a place, such as the spotting locations at an airport. The place stays one place, and the spot is an extra tag you choose under Place name. Report → Location counts them.

**Flickr groups**
- **Tools → Report → Flickr → Groups** downloads the groups you run or are a member of.
- When you upload a public photo, Keepsake suggests groups for it, learned from your photos already in them. Nothing is ticked for you, and you see whether each group took the photo.

## Fixed in 0.21.0

- **Burst videos** move in even steps, so a steady plane no longer jitters.
- **Bursts:** copies saved by one press of the shutter count as one photo.

Original photos and videos are never changed.

# Keepsake 0.20.0

Version 0.20.0 lets you split one name into several people, and fill in missing flight details from a spreadsheet. It has everything in 0.19.0. No schema change: 0.15.0 to 0.20.0 open the same library.

## New in 0.20.0

**Split one name into several people**
- For faces that were named together, such as several children: **Tools → Names → Split…**, or right-click the name under By face and choose **Split into people…**
- Faces that look like people you have already named come first, with that name filled in. The rest are in groups that look alike. Untick the wrong ones, type the right name and click **Name**. You have 2 seconds to undo.
- **Sort again** uses the names you have just given to find more of each person. Move the slider to **Stricter** if a group mixes two people.
- Only the faces you name change. Other people in the photos keep their names.

**Missing flight details**
- **Tools → Flight matching → Missing details** finds the aircraft photos with no flight number, From, To or airline, and saves them as a CSV file with those left blank.
- Complete the file in a spreadsheet and choose it again: Keepsake shows what it would fill in, then fills only the blanks. What a photo already has is never replaced. Your catalog is copied first.

## Fixed in 0.20.0

- **Flight matching:** the dates, flights and pictures each have their own scroll bar. Before, a long list of pictures could not be scrolled to its end.

Original photos and videos are never changed.

# Keepsake 0.19.0

Version 0.19.0 is about people: correct a name in every photo at once, and let Keepsake match new photos to the people you have already named. It also adds a location report and better face videos. It has everything in 0.18.2. No schema change: 0.15.0 to 0.19.0 open the same library.

## New in 0.19.0

**Names: correct a name everywhere**
- **Tools → Names** lists everyone you have named, each name in a box. Correct one or several, then save. You have 2 seconds to undo.
- The new name goes into the tags and the sidecar of every photo that person is in, and into By face, search and their face video.
- **One person under two spellings?** Give one the name of the other and tick that they are the same person. Joining them cannot be undone.
- If Keepsake is closed before a change is done, it finishes the next time it is open.

**Match faces: name new photos of people you know**
- **Tools → Match faces** compares every face with no name with everyone you have named, and shows the likely matches by person. Click the wrong ones, then confirm the rest.
- Nothing is named until you confirm it. Faces that are too small are left out.
- After an import has been searched for faces, a notice tells you when there are matches.

**Location report**
- **Tools → Report → Location** counts your photos and videos by the country, city and place name you gave them. Find a place, open its photos, or export the list to CSV.

**Not a face**
- In **Name and find**, **Not a face** hides a hand or anything else taken for a face. You have 2 seconds to undo.

## Better in 0.19.0

**Face videos**
- Keepsake chooses better photos: sharper ones, with the head turned a similar way from one to the next. It also evens out the light between them.
- Small, soft photos, often the older ones, are shown smaller over a blurred background instead of being enlarged. You can turn this off.

## Fixed in 0.19.0

**Add route with Flightradar24**
- Keepsake asked too fast. When Flightradar24 said to slow down, photos failed for good. Now it asks about once every 7 seconds, and if told to slow down it waits and goes on by itself.
- Photos from the last hours of the UTC day (the evening, in North America) failed when Add route was run on them at once. Now they wait until three hours after they were taken, and are then looked up by themselves.
- **Photos that failed before:** run Add route on them again.

Original photos and videos are never changed.

# Keepsake 0.18.2

Version 0.18.2 keeps Read aircraft going when the graphics card stops responding. It has everything in 0.18.1. No schema change: 0.15.0 to 0.18.2 open the same library.

## Fixed in 0.18.2

**When the graphics card hangs**
- **Before,** the photo being read failed with a GPU error, and so did every photo after it until you restarted Keepsake.
- **Now,** Keepsake goes on with the processor by itself and does the same photo again. It is slower, but no photo fails because of the hang. The same goes for finding faces, tagging photos and finding duplicates.
- The graphics card is used again after you restart Keepsake. If it keeps hanging, turn off **Use the graphics card when possible** in Settings.
- **Photos that failed before:** run Read aircraft on the same folder or dates again, and they are read.

**Old failures are no longer reported as new**
- After reading a folder, the Read aircraft window could say that some photos could not be read, with an error from an earlier day. Photos you have accepted or dismissed since no longer count.

**Animals named like people are in By subject**
- Photos you gave a name such as **monkey** or **dog**, as if it were a person, were missing from **By subject**. They are now under **Animals**. Your keywords are not changed.

Original photos and videos are never changed.

# Keepsake 0.18.1

Version 0.18.1 lets you browse your other photos by what is in them, and add the country, city and place name to a photo. It has everything in 0.18.0. No schema change: 0.15.0 to 0.18.1 open the same library.

## New in 0.18.1

**By subject**, a new choice above the sidebar tree
- **For the photos with no aircraft and no people:** groups such as Animals, Nature, Food & drink and Transport, then each subject, year and month, with counts.
- **It uses the tags made on your computer** by Tag photos. Photos the AI was not sure of are under **Not sure**, and those with no tag under **No subject yet**.
- **You correct it by dragging:** drop photos on the right subject. Your own choice always wins over the AI's.
- Your other keywords are under **My keywords**.

**Country, city and place name**
- Three new fields in the panel beside a photo, for one photo or for all those selected.
- They are kept as keywords with your other edits, so you can search for them.
- They are not filled in from a photo's GPS position yet.

Original photos and videos are never changed.

# Keepsake 0.18.0

Version 0.18.0 makes videos of your aircraft over the years, and makes face and burst videos much sharper. It has everything in 0.17.2. No schema change: 0.15.0 to 0.18.0 open the same library.

## New in 0.18.0

**Aircraft videos** (Tools → Aircraft videos)
- **One aircraft over the years, an airline, one type in an airline, or a type.** For one aircraft you get a picture for each day or each year. For the others you get one picture of each aircraft, or one of each aircraft a year or a day.
- **Keepsake picks the best photo:** sharp, well lit, the whole aircraft in it, and only that aircraft when it can. Photos you gave stars go first. This is done on your computer.
- **You decide:** use another photo, leave one out, or drag them into your own order. Your changes are kept for the next time.
- **Every aircraft is in the middle and about the same size**, never cut off and never mirrored. A line at the bottom says the registration, airline, type and date; you can turn it off.
- **Photos that cannot be used are counted**, those with no date or with two registrations. Click the count to see and correct them, then go back to your video.

**Sharper face and burst videos**
- **Made from the photo itself**, also from a RAW, when the preview is too small. Before, many were made from a small preview.
- **HD or 4K**, with the new Size choice.
- **The colours are those of your photos.** Before, they were slightly off.
- **Burst videos move more smoothly**, at 60 pictures a second.
- They take longer to make, and the files are bigger.

Original photos and videos are never changed.

# Keepsake 0.17.2

Version 0.17.2 backs up your Keepsake database by itself: the names, tags, dates, ratings and edits that exist nowhere else. It has everything in 0.17.1. No schema change: 0.15.0 to 0.17.2 open the same library.

## New in 0.17.2

**Database backups**
- **By itself, once a day or once a week**, while Keepsake is open. Choose a folder in Tools → Backup → **Database only**, best on another drive. Until you do, nothing is backed up by itself.
- **Small.** Your photo and video files are not in it. A library of 130,000 items takes about 730 MB.
- **How many are kept:** the last 7 days, then one a week for 4 weeks. Once a week, it is the last 7 weeks, then one a month for 4 months. You can change the numbers. An old backup goes only after a new one has been made and checked.
- **Restore…** takes the database back to the day you choose. Your database as it was is kept first, in the library's `backups` folder, and Keepsake restarts by itself.
- If the drive is not connected, Keepsake tells you once, and backs up when it is.

**Backup screen**
- It starts with a choice, **Photos and videos** or **Database only**, and every button says which one it is for. The backup of your photos and videos works as before.

Original photos and videos are never changed.

# Keepsake 0.17.1

Version 0.17.1 uses the dates you enter for photos with no date when you make a face video. It has everything in 0.17.0. No schema change: 0.15.0 to 0.17.1 open the same library.

## New in 0.17.1

**Face video, one photo a day**
- **Photos with no date are sorted by the date you entered** for them in the No date or Pictures of pictures report, oldest first. Those with no entered date come last.
- **The date you entered is shown** under each of these photos: in their panel, in the film strip, in between the dated days, and in the photo's details.
- Photos you have placed in the film strip or in between days stay where you put them.
- In the light theme, the text and the × on the film strip's photos were almost invisible. They can be read now.

Original photos and videos are never changed.

# Keepsake 0.17.0

Version 0.17.0 turns bursts into smooth videos, finds duplicates more strictly, and helps with photos that have no date. It has everything in 0.16.6. No schema change: 0.15.0 to 0.17.0 open the same library.

## New in 0.17.0

**Burst videos** (Tools → Burst videos)
- **Keepsake finds your bursts and makes a smooth video of one**, of aircraft, people or anything else. The pictures in between are made on this computer.
- **Hold it steady**, on at first, evens out the camera's wobble and shows a little less than the photos. Turn it off to keep the photos whole.
- **Several bursts in one video:** tick them in the list and drag them into order. **Play in reverse** runs the whole video backwards.
- **Five speeds**, from a quarter of the real speed to twice as fast.
- **Sound:** one of five recordings of planes, or your own sound file or video. It is an effect, not the sound of that plane.
- How natural it looks depends on the burst. A little of the background can move along with a plane.

**Duplicates**
- **Only photos of one moment are grouped:** taken within 3 seconds of each other, or the time you set with a slider, and nearly the same.
- **You decide what to keep**, one photo or several. Marks left over from earlier groups can be taken off.
- The days, the groups and the picture scroll separately, and the picture shows large with its tags and stars to edit.
- **Hide duplicates** hides the ones you did not keep. Files are never deleted, and burst videos still use every photo.

**Reports**
- **No date:** photos with no date, by the person they are mostly of, from younger to older. The ages are estimates made on this computer. Edit names, tags and dates for one photo or several.
- **Pictures of pictures:** likely photos and scans of prints, to confirm, with the date the original was taken.
- **Faces:** **Don't know them** takes strangers off the faces with no name.

**Face video**
- Uses the photos where the person is the primary face; **All photos** takes the rest too.
- Can show one photo a year, from the same time of year where there is one, or the days of one year.
- Photos with no date can be dragged in between the dated days.

There are topics on these in Tools → Help. What you choose is kept in the library folder. Original photos and videos are never changed.

# Keepsake 0.16.6

Version 0.16.6 tells who each photo is mostly of: its primary face. It has everything in 0.16.5. No schema change: 0.15.0 to 0.16.6 open the same library.

## New in 0.16.6

**Faces**
- **Each photo can have one primary face**, who it is mostly of; every other face in it is secondary. Keepsake picks the most prominent face, by its size, its place in the picture and whether it looks at the camera. When it is too close to call, as in a posed group, nobody is primary.
- **In the viewer**, press P to show the faces: the primary one has a ★. Click a face to **Make primary** or **Make secondary**; **Choose the primary face automatically** takes your choice back.
- **By face:** right-click a person → **Show where they are the primary face** opens only the photos that are mostly of them.
- There is a topic on it in Tools → Help.

**Fixed**
- In the viewer, Esc did nothing after a face's menu was closed.

Your choices are kept in the library folder. Original photos and videos are never changed.

# Keepsake 0.16.5

Version 0.16.5 explains, step by step, how to match faces and aircraft. It has everything in 0.16.4. No schema change: 0.15.0 to 0.16.5 open the same library.

## New in 0.16.5

**Help**
- **Faces**, five topics: find the faces in your photos, name many at once, find every photo of one person, make a face video, and what to do when a day is missing from the video.
- **Aircraft**, six topics: read the registration, airline and type, review what was read, ask an online AI about a hard one, find the photos still to identify, add the flight and route, and match flights outside Keepsake.
- Tagging photos has a topic of its own.
- They are in Tools → **Help** → How to. Type `faces:` or `aircraft:` in the search box to see only those.

Original photos and videos are never changed.

# Keepsake 0.16.4

Version 0.16.4 searches new photos for faces after each import, so you no longer have to start the search yourself. It has everything in 0.16.3. No schema change: 0.15.0 to 0.16.4 open the same library.

## New in 0.16.4

**Faces**
- **New photos are searched for faces after each import**, when both On-device AI and Recognise faces are on in Settings. The search runs in the background on this computer, and no face is sent anywhere.
- It covers the photos from that import. For photos imported earlier, and folders you add to the library, use **Search all** in Settings → Recognise faces.
- You still name the faces yourself. A new day appears in a person's face video once you have named them in a photo from that day.

Original photos and videos are never changed.

# Keepsake 0.16.3

Version 0.16.3 starts an import much sooner when the card still holds photos you have already imported. It has everything in 0.16.2. No schema change: 0.15.0 to 0.16.3 open the same library.

## New in 0.16.3

**Import**
- **Importing to one destination no longer reads your older photos again.** Before copying, Keepsake used to read every photo on the card that was already imported, from the card and from the destination. The fuller the card, the longer it took, with nothing to show for it on screen.
- **Importing to two destinations** still checks the older photos, and now shows how far it is ("Checking files already copied: 12 of 177"). **Stop** works while it does.
- New photos are checked as before: each copy is read back twice.

Original photos and videos are never changed.

# Keepsake 0.16.2

Version 0.16.2 groups the small faces too, so far fewer faces are left to name one by one. It has everything in 0.16.1. No schema change: 0.15.0 to 0.16.2 open the same library.

## New in 0.16.2

**Report → Faces, faces with no name**
- **Small faces are grouped too.** They used to be left out, so in a large library most faces ended up in Not grouped. Up to 30,000 faces are now compared at once.
- The faces in a group are at least 60% alike, or as alike as your **Name and find** setting asks when that is stricter. A group can still hold a wrong face: look through it, and untick the ones that are not the person, before you name it. Name and find works as before.
- **Not grouped** now shows the newest faces first, and those with no date last.
- In **Not grouped**, the name box comes after the first two lines of faces, and stays in view while you scroll through the rest.

Original photos and videos are never changed.

# Keepsake 0.16.1

Version 0.16.1 shows you the whole photo a face is from, and gives you 2 seconds to change your mind when naming faces. It has everything in 0.16.0. No schema change: 0.15.0 to 0.16.1 open the same library.

## New in 0.16.1

**Report → Faces, faces with no name**
- **Show picture** under a face shows the whole photo it is from, with that face outlined, its file name and its date. **← Back to report** (or Esc) returns to the report as you left it: the same ticks, groups and place on the page.
- **Name** and **Not a face** now wait 2 seconds before saving, with **Undo** beside them (or press Esc). Undo saves nothing, and your ticks and the name you typed stay. Leaving the report during the 2 seconds saves at once.

## Fixed in 0.16.1

- Faces ticked under **Not grouped** could lose their ticks when a group above was named.

Original photos and videos are never changed.

# Keepsake 0.16.0

Version 0.16.0 makes a face video: one photo of a person for each day, oldest to newest, showing how they changed. It has everything in 0.15.4. No schema change: 0.15.0 to 0.16.0 open the same library.

## New in 0.16.0

**Face video**
- Right-click a person in **By face** → **Make a face video…**, or **Face video…** beside them in Report → Faces. It uses the faces you have confirmed as that person.
- Keepsake picks the best photo of each day, on your computer: alone in the picture first, then facing the camera, big, sharp and well lit.
- Click a day to choose another of its photos or leave the day out. Limit the dates with **From** and **To**, and set how long each day shows (0.05 to 2 seconds; 1 second to start).
- **Drag a day** to change the order; **Back to date order** undoes it.
- **Photos with no date** are in a panel of their own, copies of one photo shown once. Drag the ones you want into the **film strip**, in the order you want: they play before the first dated day. Those you leave in the panel are not in the video.
- **Make video** saves a square 1080 × 1080 MP4 with the eyes lined up from photo to photo and a short blend between them. There is no sound yet.
- Your choices are saved for each person.

**Report → Faces**
- The report uses the whole width of the window, and the faces with no name are twice as big.
- The faces in each group, and in Not grouped, are in date order, with those from photos with no date first.

Original photos and videos are never changed.

# Keepsake 0.15.4

Version 0.15.4 gives edit suggestions for up to 10 photos at once and sends them to Camera Raw together. It has everything in 0.15.3. No schema change: 0.15.0 to 0.15.4 open the same library.

## New in 0.15.4

**Edit suggestions and Send to Camera Raw for up to 10 photos**
- Select up to 10 photos, right-click → **Edit suggestions…**. Videos in the selection are left out; with more than 10 selected the entry is greyed out and says to select fewer.
- The window has a tab for each photo, with its own suggestions. **Ask Claude (or ChatGPT, Gemini) for all** asks about each photo, one question per photo.
- **Tick all** ticks every suggestion that moves a Camera Raw slider, on every photo; **Untick all** clears them. Single boxes still work.
- **Send n to Camera Raw** gives each photo its own values, then opens them all in Photoshop in one go, so the RAWs come up together in one Camera Raw window with its filmstrip, each with its own sliders set. A RAW's values go in Camera Raw's `.xmp` beside it, as before; every other photo gets its own preset, **Keepsake › Keepsake - <file name>**. The previous batch's presets are removed, so the Keepsake group holds only the latest; your own presets are never touched.
- One photo works as before.

Original photos and videos are never changed.

# Keepsake 0.15.3

Version 0.15.3 lets you decide photo by photo when accepting a group of flight matches. It has everything in 0.15.2. No schema change: 0.15.0 to 0.15.3 open the same library.

## New in 0.15.3

**Flight matching review: a group's photos as a grid at Accept**
- Clicking **Accept…** on a group shows all its photos beside the list as large thumbnails, each with its file name and the time it was taken to the millisecond (most photos have whole seconds stored, so they show `.000`).
- **Click** a thumbnail to see it large; **‹ Back to the photos** returns to the grid, and **Reject this one** / **Accept this one** decides it.
- **Right-click** a thumbnail to **Accept** or **Reject** it. A rejected photo is dimmed with a red ✕.
- The main button says what it will do ("Accept 7 photos, reject 1") and does both at once: the accepted photos get the keywords settled on in the box, the rejected ones are rejected.

Original photos and videos are never changed, and capture times are never changed.

# Keepsake 0.15.2

Version 0.15.2 lets you change the keywords before accepting a flight match. It has everything in 0.15.1. No schema change: 0.15.0, 0.15.1 and 0.15.2 open the same library.

## New in 0.15.2

**Flight matching review: change the keywords before accepting**
- **Accept…** (and **This one…**) now opens the keywords it will write, for the photo or the whole group, before anything is written.
- **Keywords now:** every keyword the photos have, with ✕ to remove one (click a struck-out one to keep it). Those the chosen flight disagrees with come struck out.
- **Add:** every keyword of the flight you chose that the photos lack: Registration, Flight, From, To and their countries, even where a photo already has some of them. ✕ to drop one, click one to change it.
- **Your own:** pick a kind (Registration, Flight, From, From country, To, To country, Airline, Type, or any keyword) and type a value. An airport brings its country, as Add route does (To DXB → To country United Arab Emirates).
- **Accept N photos** writes exactly that list: each photo loses the removals it has and gains the additions it lacks.

Original photos and videos are never changed, and capture times are never changed.

# Keepsake 0.15.1

Version 0.15.1 makes reviewing flight matches much quicker and reads the matches file more carefully. It also stops Flightradar24 being asked the same wrong registration every minute. It has everything in 0.15.0. No schema change: 0.15.0 and 0.15.1 open the same library.

**If you imported a matches file with 0.15.0:** 0.15.0 accepted some matches the file itself warns about. To start clean, restore the catalog from the library's `backups` folder (`catalog-before-flight-import-….db`, with Keepsake closed) and import the file again with 0.15.1.

## New in 0.15.1

**Flight matching review**
- **One decision for a burst:** photos of the same day whose match says the same are one entry ("19 photos · A7_00620.ARW to A7_00638.ARW · 14:19 to 14:22"). Accept, This one, None of these and Change my decision apply to all of them; each photo keeps its own keywords. Untick **Group same flight, same day** to see one entry per photo.
- **Accept tags the photo:** the flight's registration, and its Flight / From / To keywords, are added where the photo has none, and you're told what was added. If the flight disagrees with keywords you entered, you're asked first and can accept while keeping yours.
- **The file's notes are read:** "On the ground at …" means the data had no take-off or landing at the photo's time, only the plane's flight before or after it. That flight is now shown as **not this flight**, with how long before or after the photo it was, and only the registration is tagged. Rows noting "photos may be from elsewhere" are never accepted at import. An airport the file calls a mis-assigned small field is not made a keyword.
- **Easier to go through:** the photo, about three times bigger, with all its keywords and AI tags beside the list (‹ › steps through a burst); a year › month › day tree; the most sure matches first (or by date); plain wording ("97% sure", "Same registration as your keyword"); **Show its day** selects the photo and **Back to flight matching** returns to it.
- **Add keywords to accepted** (for matches accepted at import) adds the registration too.

**Flightradar24**
- A registration with a stray character (such as a trailing backslash) is cleaned before asking. One Flightradar24 says is not a registration is not asked again; it used to be asked every minute.

Original photos and videos are never changed, and capture times are never changed.

# Keepsake 0.15.0

Version 0.15.0 adds **Flight matching**: export your aviation photos with the time exactly as the camera recorded it, so a separate process can find the flight behind each photo, then bring the matches back and review them. It has everything in 0.14.3.

**Upgrading from 0.14.x:** the first time 0.15.0 opens your library it updates the catalog (schema 26). Older versions cannot open it after that, so install 0.15.0 on every computer that opens the library.

## New in 0.15.0

**Flight matching** (sidebar → Tools → **Flight matching**)
- **Export:** one CSV row per photo taken from 2010 on, aviation photos only unless you untick the box. The capture time is read from the original file exactly as the camera wrote it (no time-zone change), with sub-seconds, the camera's offset, camera serial number, lens, focal length, GPS, and your registration, fin, airline, type, keywords and caption. A RAW+JPEG pair is one row. Photos on an unplugged drive use what the library knows, and the file says so. A summary at the end counts the rows, those with a registration or missing a time, the dates and the rows per camera.
- **Import:** choose a matches file (one row per photo id). You first see what it would do: counts by status, new and changed matches, photo ids not in this library, rows that cannot be read, and any match that disagrees with a registration or flight you entered yourself. Nothing is written until you click **Import**, and the catalog is copied to the library's `backups` folder first. Importing an updated file again replaces only the photos in it.
- **Review:** filter by status, decision and conflicts; accept the match or one of its candidates, reject all, or review again. **Add route keywords to accepted** adds the flight, from and to keywords (as Add route does), so Flickr descriptions and Report → Flights use them. Your own registration, keywords and captions are never overwritten.
- From the command line: `keepsake flights export | preview | import --yes | status`.

Original photos and videos are never changed, and capture times are never changed.

# Keepsake 0.14.3

Version 0.14.3 lets you remove wrong on-device AI tags several at a time, on one photo or on many photos at once. It has everything in 0.14.2. No schema change: 0.14.0 to 0.14.3 all open the same library.

## New in 0.14.3

**Remove several AI tags at once**
- **One photo:** in the inspector's **AI tags**, click tag names to pick them (or **Pick all**), then **Remove N AI tags**. ✓ (keep as a keyword) and ✕ (remove one) still work on each tag.
- **Many photos:** select several (Shift-click or drag a rectangle). The inspector now shows **AI tags** for the whole selection, each with how many photos have it, e.g. **Dog (12 of 40)**, most common first. Pick the wrong ones and click **Remove … from all**, or ✕ one tag to remove it from all of them.
- Removed tags are gone for good: tagging the photos again doesn't bring them back. A keyword of the same name that you added yourself stays. Photos that didn't have the tag are not touched.
- More than 50 photos are done in the background with progress, like other edits to many photos.

Original photos and videos are never changed.

# Keepsake 0.14.2

Version 0.14.2 finds a photo's flight when you read its aircraft, so one Accept adds both the aircraft and its route. It has everything in 0.14.1. No schema change: 0.14.0, 0.14.1 and 0.14.2 open the same library.

## New in 0.14.2

**Read aircraft on one photo finds its flight**
- Read one photo's aircraft: right-click → **Read aircraft**, Ctrl+R, the viewer's **Read aircraft**, or **Read with AI**.
- Once a registration is ticked, the review window asks for that aircraft's flight at the photo's time. It then shows the route (e.g. **YYZ (Canada) → LHR (United Kingdom)**), the flight number, when the photo was taken in it, and the route keywords, ticked.
  - If two flights are about equally close to the photo's time, you pick one.
  - Untick any route keyword you don't want. Untick the registration and the flight is dropped.
- **Accept** adds the aircraft and route keywords together. Ticked photos of the same burst get them too.
- This needs **Find the route online** on, with your OpenSky or Flightradar24 details saved, and a photo taken on or after 1 January 2023.
- Reading a folder, dates or several photos looks up no flights, so no credits are used unexpectedly. **Add route** is still the way to do many photos.

Original photos and videos are never changed.

# Keepsake 0.14.1

Version 0.14.1 sends edit suggestions to Photoshop's Camera Raw with the sliders already set. It also gives JPGs saved in a separate edits folder their RAW's keywords, and keeps them up to date when you tag the RAW later. It has everything in 0.14.0. No schema change: 0.14.0 and 0.14.1 open the same library.

## New in 0.14.1

**Send to Camera Raw**
- In **Edit suggestions**, each suggestion that maps to a Camera Raw slider shows its value and a tick box, e.g. "Send to Camera Raw: Highlights −60, Whites −15". This works for Keepsake's own suggestions and the AI's.
- Tick the ones you want and click **Send to Camera Raw**:
  - **For a RAW**, Keepsake writes Camera Raw's settings file beside it (`A7405195.xmp`) and opens it in Photoshop with those sliders already moved. Keepsake never overwrites settings you made yourself in Camera Raw or Lightroom.
  - **For a JPEG, HEIC or TIFF**, Keepsake writes one Camera Raw preset, **Keepsake › Keepsake suggestion**, which you apply with one click.
- Set up Photoshop in Settings → **Open in** so the photo opens by itself.

**Edited photos folders**
- In Settings → **Edited photos folders**, add the folder where Camera Raw or Topaz Photo saves your edited JPGs. It can be inside a folder already in your library.
- A JPG saved there gets the keywords, rating, label and comment of the RAW it was made from, wherever that RAW is in your library. This happens a few seconds after it is saved.
  - Camera Raw's `A7405195.jpg` and Topaz's `A7405195-denoise-sharpen.jpg` both match `A7405195.ARW`.
  - The RAW must have been taken at the same moment with the same camera, so repeated camera numbers from another card are not mixed up.
  - If no RAW fits, or several do, nothing is copied, and the scan says why.
- **Match now** matches the JPGs already in the folder.

**A RAW's later tags reach its JPG**
- When you tag the RAW after its JPG was matched, the JPG follows. A keyword added to the RAW is added to the JPG, and one taken off is taken off. This also covers stars, colour labels and comments.
- Keywords you gave the JPG yourself stay, and edits to the JPG never change the RAW.

Original photos and videos are never changed.

# Keepsake 0.14.0

Version 0.14.0 shows a JPG you edit from a RAW without scanning the folder again, with the RAW's keywords. It also writes titles and descriptions for aircraft photos sent to Flickr, and fixes the Import button and the right-click menu. It has everything in 0.13.15.

**Upgrading from 0.13.x:** the first time 0.14.0 opens your library it updates the catalog (schema 25). Older versions cannot open it after that, so install 0.14.0 on every computer that opens the library.

## New in 0.14.0

**An edited JPG shows up by itself**
- Open a RAW in Photoshop or Topaz Photo (right-click → **Open in**) and save a JPG next to it with the same name (`A7405195.ARW` → `A7405195.jpg`). Keepsake notices the new file within a few seconds and shows it, with no **Scan again**.
- The JPG is its own item, so you can rate, tag and upload it on its own. It gets the RAW's keywords (aircraft, people and route keywords too), and its rating, label and comment if the JPG has none. The inspector says **Keywords from A7405195.ARW**.
- Keepsake waits while you have photos selected, the viewer open or a right-click menu open, then catches up.

**Upload to Flickr: titles and descriptions for aircraft photos**
- Aircraft photos are titled `Airline - Registration` and described from their flight keywords, for example "Flight AC409 from YUL to YYZ on Air Canada using Airbus A220-300 with registration C-FDUY.". Only what the photo's keywords say is used.
- The upload window has a **Description** box for each photo; what you type there is what is sent.
- Every photo gets the tag `processed by Keepsake`. Remove it from a photo's tags if you don't want it.

**Aircraft report: the Waiting for review tile opens them**
- Click **Waiting for review** to open the review window on every photo waiting.

## Fixed in 0.14.0

**The Import button says why it is greyed out**
- In the card Import window, the reason now stands beside **Import** and is its tooltip: no destination, nothing selected, both destinations on the same disk, a missing drive, or not enough space. While the destination is checked it says so.
- Import could stay greyed out after you corrected the destination, when an older, slower check answered last. Only the latest check counts now.

**The photo menu acts on the photo you right-clicked**
- If the list was refreshed while a right-click menu was open (an import or scan finishing, or a report grid dropping a photo), **Read aircraft** and the other actions could go to another photo, and showed that photo's old reading. They now act on the photo you right-clicked, or the menu closes if it is gone.

**Right-click menus stay inside the window**
- On the last row of photos the menu ran off the bottom of the window. Menus now open above or to the left when there is no room, and scroll if taller than the window.

Original photos and videos are never changed.

# Keepsake 0.13.15

Version 0.13.15 fixes the photo grid showing only two or three columns in a full-screen window. It has everything in 0.13.14. No schema change: 0.13.14 and 0.13.15 open the same library.

## Fixed in 0.13.15

**The grid fills the window**
- After a search or filter that found nothing, the grid could come back with two or three columns on the left of a wide window, until Keepsake was restarted. It now uses the full width, and follows the window as it is resized.
- Original photos and videos are never changed.

# Keepsake 0.13.14

Version 0.13.14 lets the aircraft report's By year open the aircraft photos that name nothing, a year, month or day at a time. It has everything in 0.13.13. No schema change: 0.13.13 and 0.13.14 open the same library.

## New in 0.13.14

**Aircraft report: By year, the photos naming nothing**
- By year has a **Not named** column: each year's aircraft photos that name no airline, type or registration.
- Click a year (or its Not named number) to see exactly those photos. **Undated** opens those with no date.
- Click **▸** beside a year to see its months, and beside a month to see its days, each with its count; click one to see its photos.
- As you name them, photos leave the grid when you move on, and the counts go down.
- Original photos and videos are never changed.

# Keepsake 0.13.13

Version 0.13.13 adds a face report: who is named and in how many photos, the faces with no name yet, and naming a group of look-alike faces in one go. It has everything in 0.13.12. No schema change: 0.13.12 and 0.13.13 open the same library.

## New in 0.13.13

**Report → Faces**
- Tools → **Report** → **Faces** lists everyone named in your photos, A to Z, with how many photos each is in and how many of their faces are named. Click a heading to sort; click a name to see exactly their photos, and **Report** to come back.
- **Faces with no name** says how many faces have no name yet, in how many photos. **Show these photos** opens them.
- Those faces are put into groups that look alike, biggest group first, each face ticked. Untick any that are not that person, type a name (names you used before are offered) and click **Name**: they are all named at once, and the name goes to each photo's sidecar and keywords, as naming one face does. One face a photo is named.
- **Not a face** hides the ticked faces for good. Faces too small to compare, or like no other, are under **Not grouped**, to tick by hand. **Group again** groups what is left.
- Original photos and videos are never changed.

# Keepsake 0.13.12

Version 0.13.12 lets you ask for photos in plain English, takes photos you tag out of the report grids as you go, and lets one Add route accept cover the same aircraft's other photos on that flight. It has everything in 0.13.11. No schema change: 0.13.11 and 0.13.12 open the same library.

## New in 0.13.12

**Ask in plain English**
- Type a question in the search box and click **Ask** (or press Ctrl+Enter; ⌘↩ on a Mac), for example "aircraft with nothing named", "KLM photos from 2019", "Boeing 737 last summer" or "registrations from 2023 on without a flight". Enter alone still searches the words, as before.
- The photos open as thumbnails under **Ask › "your question"**, with a line saying how it was understood: dates, seasons, "last year", stars, videos, aircraft, "without …", and your own airline, type, registration, airport and camera names.
- Words this computer can't place go to your AI (Settings → Tag with AI), if you have set one up. Only the question, today's date and your keyword, camera and lens names are sent, never a photo. Without an AI, those words are searched as words, and the line says so.
- **Show its day** (right-click, or Ctrl+D) and **Back to your question** work from the answer.

**Tagged photos leave the report grids**
- In a grid opened from a report (the aircraft report's To fill in tiles, a report row, an Ask question), a photo you tag so it no longer belongs is counted out at once and marked **✓ done**.
- It stays while it is selected, so you can add its airline and type too, and leaves the grid when you select another photo or close the viewer.
- The aircraft report's To fill in counts follow.

**Add route: one accept for the same aircraft**
- Accepting a flight for one photo now accepts it for the window's other photos of the same aircraft (same registration or transponder code) that are offered that same flight, with the same keywords ticked. The window says how many more were added.
- Photos of that aircraft on another flight, and photos that already have other route keywords, are left for you to choose.

## Fixed in 0.13.12
- Show its day then straight back (Ctrl+D twice, quickly) could leave no photo selected.
- Original photos and videos are never changed.

# Keepsake 0.13.11

Version 0.13.11 shows the aircraft photos you still have to fill in: those naming nothing, and recent registrations with no flight. It has everything in 0.13.10. No schema change: 0.13.10 and 0.13.11 open the same library.

## New in 0.13.11

**To fill in, in the aircraft report**
- Tools → Report → Aircraft has a **To fill in** box with two tiles, each with its count:
  - **Nothing named**: aircraft photos (tagged Airplane, or with a keyword under Aircraft) with no airline, type or registration keyword.
  - **No flight**: photos from 1 January 2023 on with a registration but no flight, from or to keyword (Add route). Undated photos are left out; a route waiting for review counts once you accept it.
- Click a tile to see its photos as thumbnails, by date. Name them or add their route, then Refresh the report: the counts go down.
- **Show its day** (right-click a photo, or Ctrl+D; ⌘D on a Mac) now works on every set of photos the aircraft report opens: the tiles, the table rows and the drill-down lines. **Back to aircraft** (or Ctrl+D again) returns to those photos with the same one selected.
- Original photos and videos are never changed.

# Keepsake 0.13.10

Version 0.13.10 finds the registration from a fin that two airlines use, by the type of aircraft in the photo. It has everything in 0.13.9. No schema change: 0.13.9 and 0.13.10 open the same library.

## Fixed in 0.13.10

**A fin at two airlines gave no registration**
- When Read aircraft reads a fin but no airline (the title is out of the picture, and the photo has no airline keyword), it looks the fin up at every airline in your fin table. If two airlines use that number for different aircraft, for example Air Canada 545 (a Boeing 737 MAX 8) and Air Canada Express 545 (an Embraer E175), nothing was offered.
- It now keeps the aircraft whose type, from the national registers or the online lookup, is what the photo shows: a type read on it or named by the AI, the type it looks like, or your own Type keyword. If one is left, its registration is offered.
- If the photo shows no type, or both aircraft are of that type, nothing is offered, as before.
- Photos read before get it when you open their review; no need to read them again.
- Original photos and videos are never changed.

# Keepsake 0.13.9

Version 0.13.9 makes the AI read the whole aircraft, not only its registration, and work out which aircraft it is; it sends the AI the aircraft the photo is of; and it takes you from a photo in the aircraft tree to its day and back. It has everything in 0.13.8. No schema change: 0.13.8 and 0.13.9 open the same library.

## New in 0.13.9

**Read aircraft with AI: every marking, and the registration worked out**
- **Read registration with Claude** (and ChatGPT, Gemini) is now **Read aircraft with Claude**. In the viewer the button is **Read with AI**.
- The AI now reports every marking it can see, and where: the registration (sides, tail, under the wings, gear doors), the fin at the top of the tail or on the nose gear door, the last letters of the registration painted on their own, the aircraft's name, the airline and the type.
- When no registration can be read, it works out which aircraft it is from the rest. That answer is labelled "worked out, not read".
- The fin goes through your fin table, so its registration is offered as for a fin read on this computer. The type it names is offered too.
- Letters on the nose gear door are matched to aircraft Keepsake knows for that airline: your fin table, the Canadian and US registers, and your tagged photos.
- The aircraft's name is offered as a new keyword, **Aircraft|Name|…**, and matched to your other photos with that name.
- **Search online** (in the box that opens before sending; on unless you turn it off): when nothing is read surely, the AI also searches the web with the markings it read and the photo's month. The photo itself is never sent in the search. This costs a little more for that photo.
- A registration worked out, matched or found online is offered **unticked** unless it is the only answer and its lookup gives the airline and type the photo shows. The review window says where each one came from.
- Original photos and videos are never changed.

**From the aircraft tree to the photo's day, and back**
- In the sidebar's **By aircraft** tree, right-click a photo → **Show its day**: the sidebar switches to the date tree, opens that photo's year, month and day, and the grid shows everything shot that day with the photo selected.
- Right-click → **Back to aircraft** returns to the aircraft tree exactly as you left it: the same lines open, the same place in the list, the same photo selected. You can browse other days in between.
- **Ctrl+D** (**⌘D** on a Mac) does whichever of the two applies. A photo with no date has **Show its day** greyed out.

## Fixed in 0.13.9

**The AI was sent the wrong aircraft**
- Before sending, the photo is cut down to one aircraft. It took the aircraft the finder was surest of, which could be a small one in the background: a Lufthansa A350 filling half the frame but running off its edge lost to an Air Canada 787 behind it, and all three AIs answered Air Canada.
- It now takes the aircraft the photo is of: the biggest for how sure the finder is. Two aircraft of about the same size: the surer one, as before.
- Photos read before keep their answer until you read them again.

# Keepsake 0.13.8

Version 0.13.8 lets you give the AI a hint when you ask it to read a hard registration. It has everything in 0.13.7. No schema change: 0.13.7 and 0.13.8 open the same library.

## New in 0.13.8

**Your hint for Read registration with AI**
- When you pick **Read registration with Claude** (or ChatGPT, Gemini), a small box now opens before anything is sent. Type anything that can help, for example "This is a WestJet 737", "The registration is on the nose gear door" or "Ignore the aircraft in the background". Leave it empty for no hint.
- Several lines are allowed, up to 1,000 characters. Enter sends, Shift+Enter starts a new line, and Cancel or Escape sends nothing. The box starts with your last hint; **Clear** empties it.
- The AI is told to use your hint to know where to look, never as the answer: it still reads only what the photo shows, and says so in its reasoning when the photo disagrees with your hint.
- The review window shows **Your hint** under the AI's reasoning, so you can see which hint led to the answer.
- Original photos and videos are never changed.

# Keepsake 0.13.7

Version 0.13.7 reads small and widely spaced letters on aircraft that do not fill the picture, and no longer dismisses a photo whose fin gives its registration. It has everything in 0.13.6. No schema change: 0.13.6 and 0.13.7 open the same library.

## Fixed in 0.13.7

**Small registrations and spaced-out titles**
- On an aircraft a third of the picture wide or less, Read aircraft could miss a registration about 12 px high and read only pieces of a widely spaced title, for example Air Canada's `AIR CANADA` read as ANA, or as nothing.
- When nothing on the aircraft reads as a registration, it is now read again twice as big. Pieces of one line of text are also read together, so the title is read whole.
- Photos read before need **Read aircraft again** to get it. Reading a photo where no registration is found takes a few seconds longer.
- Original photos and videos are never changed.

**A photo read with only its fin was dismissed**
- When Read aircraft read a fin (fleet number) but no registration or airline title, the photo was marked Dismissed at once, even though the review window offered the registration that fin stands for.
- Such a photo now waits for review. It is set aside only when the fin table has no registration for its fin.
- Photos dismissed this way wait for review again the next time you open the review window for them; no need to read them again. Photos you dismissed yourself stay dismissed.
- **Read aircraft again** on a folder no longer keeps a dismissal that only meant nothing was read.
- Original photos and videos are never changed.

# Keepsake 0.13.6

Version 0.13.6 can ask Claude, ChatGPT or Gemini to read a hard registration, and offers a registration from the fin when the airline's name is not in the picture. It has everything in 0.13.5. No schema change: 0.13.5 and 0.13.6 open the same library.

## New in 0.13.6

**Read registration with AI**
- Right-click one photo (in the grid, the details view or the viewer), or use the viewer's **Read registration** button, and pick Claude, ChatGPT or Gemini (the one you set up in Settings).
- A full-size copy, cropped to the aircraft, is sent; the thumbnail is never used. It runs in the background.
- What the AI read, how sure it is and **why it thinks so** wait in the Read aircraft review window. Nothing is added until you accept it, and the registration is checked against the registration lists and the online lookup like one read on this computer.

**Greyed-out entries say why**
- Menu entries and viewer buttons that do not apply (for example to a video, or to more than one photo) are shown greyed out, and their tooltip says why.

## Fixed in 0.13.6

**A fin with no airline read**
- When the fin (fleet number) was read but not the airline's name, Read aircraft offered nothing, even when the fin table knew it.
- It now uses the photo's own airline keyword, and otherwise the fin table alone. The review window says where the airline came from. Photos read before get it without being read again.
- Original photos and videos are never changed.

# Keepsake 0.13.5

Version 0.13.5 fixes a rare hang in the background work. It has everything in 0.13.4. No catalog change: 0.13.4 and 0.13.5 open the same library.

## Fixed in 0.13.5

**Background work no longer gets stuck**
- When a photo's drive was not connected and Read aircraft (or Tag with AI) asked for its thumbnail, the background work could keep waiting for a thumbnail that nothing was going to make. `keepsake renders run` then never finished.
- It now stops waiting once no thumbnail is being made. The photo's job stays queued and is done when its drive is back.
- Original photos and videos are never changed.

# Keepsake 0.13.4

Version 0.13.4 lets you tag photos by dragging them onto the sidebar's aircraft and face trees. It has everything in 0.13.3. No catalog change: 0.13.3 and 0.13.4 open the same library.

## New in 0.13.4

**Drag photos onto the aircraft tree**
- Select one or more photos, press on one of them and drag it onto an airline, type or registration under **By aircraft**. A label shows what will happen, such as "Tag 3 photos: Air Canada › Boeing 787-9", and the line is outlined.
- The photos get that line's airline, type and registration in place of their old ones. On an airline or type line, only what the line names changes: the photos keep their other aircraft details. Their other keywords, such as the route, stay.

**Drag photos onto a name in the face tree**
- Drag photos onto a person under **By face** to make them that person's photos.
- A photo with one face has that face named as the person. On a photo with several faces, faces named as someone else lose their name. The other people's names come off the photos' keywords.
- On a photo with no face, or several, only the keyword says who it is: it comes off again if that photo's faces are changed later and none of them is the person.

**Good to know**
- Press **Esc**, or let go anywhere else, to cancel. A click on a selected photo still selects just that one, and a drag that starts on a photo that is not selected still draws a selection rectangle.
- Only the catalog and the sidecars change. Original photos and videos are never changed.

# Keepsake 0.13.3

Version 0.13.3 makes adding and removing keywords fast in a large library. It has everything in 0.13.2.

**Catalog change:** 0.13.3 moves the library to catalog version 24 the first time it opens it. This only adds an index and takes a moment. After that, 0.13.2 and older cannot open the library. Back up `catalog.db` first if you may go back.

## Fixed in 0.13.3

**Keywords**
- **Adding or removing a keyword no longer slows Keepsake down.** After each keyword change, the tag list in the toolbar was recounted. In a library with thousands of tags (Read aircraft adds one per airline, type and registration), that took about two minutes each time, with the app sluggish meanwhile. It now takes about half a second.
- **Changes to many items at once are quicker.** The inspector's rating, label, comment and keyword changes, and time shifts and time zones, now save up to 16 items together, writing their sidecars four at a time. For 200 items this is about 2 seconds instead of 6.
- **Items that would not change are left alone.** For example, removing a keyword that only 3 of 40 selected items have now writes those 3 items, not all 40.
- Sidecars are still written in full, and each change is saved only once its sidecar is written. Original photos and videos are never changed.

# Keepsake 0.13.2

Version 0.13.2 fixes reading some US registrations. It has everything in 0.13.1. No catalog change: 0.13.1 and 0.13.2 open the same library.

## Fixed in 0.13.2

**Read aircraft**
- A US registration is now read when a 1 in it is read as the letter I, or a 0 as the letter O, such as FedEx's **N319FE** read as N3I9FE. Before, it was dropped.
- Other registrations read as before.
- **Photos read before:** right-click their day or folder → **Read aircraft again** to get the registration. Photos on a network drive are read best with the drive connected: without it, Keepsake reads only the small thumbnail.

# Keepsake 0.13.1

Version 0.13.1 fixes reading some Chinese registrations. It has everything in 0.13.0. No catalog change: 0.13.0 and 0.13.1 open the same library.

## Fixed in 0.13.1

**Read aircraft**
- Chinese registrations with a letter between digits are now read, such as China Southern's Boeing 787-9 **B-20C6**. Before, they were read but then dropped, because only marks like B-1234, B-123A and B-12AB were accepted.
- Other registrations read as before.
- **Photos read before:** right-click their day or folder → **Read aircraft again** to get the registration.

# Keepsake 0.13.0

Version 0.13.0 is the first Keepsake release for the Mac. It has everything in 0.12.1. No catalog change: 0.12.1 and 0.13.0 open the same library.

## New in 0.13.0

**Keepsake for macOS (Apple Silicon)**
- The release now has `Keepsake_0.13.0_aarch64.dmg` for Macs with Apple Silicon running macOS 14 or later. Intel Macs are not supported.
- The app carries its own helpers: ExifTool, an LGPL FFmpeg built for the Mac (H.264 and HEVC with VideoToolbox), the LibRaw RAW decoder and ONNX Runtime for on-device AI. Nothing else needs installing.
- **First open:** the Mac app is not notarized yet, so macOS says it cannot check Keepsake for malicious software. Drag Keepsake to Applications, open it once, then go to System Settings → Privacy & Security and click **Open Anyway**. After that it opens normally.

**Windows**
- Nothing changes. The same four Windows installers (x64 and ARM64, setup and MSI) are in the release, and upgrading installs straight over 0.12.x.

# Keepsake 0.12.1

Version 0.12.1 fixes upgrading Keepsake on Windows. It has everything in 0.12.0. No catalog change: 0.12.0 and 0.12.1 open the same library.

## Fixed in 0.12.1

**Upgrading on Windows**
- Installing a newer Keepsake over an older one now installs straight over it. It no longer asks to uninstall the old version first. Keepsake is closed for you if it is open (the installer asks first).
- This fixes "Error launching installer" when upgrading from 0.11.7 or earlier, and "Unable to uninstall" when Keepsake was open.
- Your library, thumbnails, AI models and settings are kept, as before.
- **Upgrading from 0.12.0:** the installer you run is 0.12.1's, so it uses the fixed behaviour.
- Reinstalling the same version, or installing an older one, still shows the "Already Installed" choice.

# Keepsake 0.12.0

Version 0.12.0 is Keepsake's first release under a licence. It has everything in 0.11.7. No catalog change: 0.11.7 and 0.12.0 open the same library.

## Copyright and licence

- Keepsake is **Copyright © 2026 Ahmad Elkays**. Tools → About and the installer now show it.
- The source code is available under the **Functional Source License 1.1 (FSL-1.1-ALv2)**. You may use, change and share it for anything except offering it, or something like it, as a commercial product. Each version also becomes Apache 2.0 two years after its release. See `LICENSE.md`.
- Earlier versions were published without a licence.
- The third-party software inside Keepsake keeps its own licences, listed on the About screen.
- Contributions: bug reports are welcome as GitHub issues. Code contributions are not accepted for now (`CONTRIBUTING.md`).

## Also in this release

Everything from 0.11.6 and 0.11.7:
- **Help** (Tools → Help): how-to topics with Find, the keyboard shortcuts, and Copy diagnostic report. Settings shows the version.
- **Sidebar trees By aircraft and By face**, and faster keyword searches.

# Keepsake 0.11.7

Version 0.11.7 adds a Help screen and shows the version in Settings. It has everything in 0.11.6. No catalog change: 0.11.6 and 0.11.7 open the same library.

## New in 0.11.7

**Help** (Tools → Help, right after Settings)
- **How to:** 15 short topics with numbered steps, such as importing a card, adding a folder, browsing by date, folder, aircraft or face, searching, rating, the viewer, fixing the time, backup, duplicates, on-device AI, Read aircraft and Flickr. Type in Find to narrow them.
- **Keyboard shortcuts:** every shortcut in one table. On a Mac, use ⌘ where it says Ctrl.
- **Get help:** the version, and **Copy diagnostic report** to paste into a bug report.

**Settings**
- The version (`Keepsake 0.11.7`) is shown under the Settings heading.

## Documentation

- The system requirements for Windows and macOS are in `docs/SPEC.md`, with memory, disk and processor use measured on a 129,000-item library.

# Keepsake 0.11.6

Version 0.11.6 adds two new sidebar trees, By aircraft and By face, and makes keyword searches much faster. It has everything in 0.11.5. No catalog change: 0.11.5 and 0.11.6 open the same library.

## New in 0.11.6

**Sidebar: By aircraft** (the sidebar's tree buttons)
- Airline › Type › Registration › Year › Month, with photo counts. Click any line to open exactly its photos.
- Names are A to Z. **No airline named**, **No type named** and **No registration named** come last.
- Years are newest first, and **No date** comes last.

**Sidebar: By face**
- Person › Year › Month, A to Z, with **Unnamed faces** last for photos that have a face with no name.

## Faster in 0.11.6

**Keyword searches**
- Opening a line that names no type or registration (for example Porter › No type named › No registration named) took up to a minute or two. It now opens in a fraction of a second, and so does any search by several keywords.

# Keepsake 0.11.5

Version 0.11.5 reads Porter's registrations, and lets the aircraft report open the photos that name no airline. It has everything in 0.11.4. No catalog change: 0.11.4 and 0.11.5 open the same library.

## Fixed in 0.11.5

**Registrations with the flag painted after them** (Read aircraft)
- Porter paints the Canadian flag right after the registration's last letter, and it was read as part of it (`C-GZQXI*I`, `C-GZOBM`), so no Porter photo was offered its registration. The flag is now left out: A7_08885.ARW offers C-GZQX beside Porter Airlines and fin 929.
- A Canadian registration is always `C-` and four letters, so one or two characters more after them are taken as the flag.
- Photos read before 0.11.5 keep what they read: right-click their folder or dates → **Read aircraft again**.

**Aircraft report: lines with no airline open their photos** (Tools → Report → Aircraft)
- In Airline › Type › Registration, **No airline named** and the types and registrations under it (and any "No type named" or "No registration named") are now links like the others. Each opens exactly its photos: those with its keywords and none of the kind it does not name.

# Keepsake 0.11.4

Version 0.11.4 reads the fin (fleet) number airlines paint on their aircraft, and uses it to find the registration when the registration itself cannot be read. It has everything in 0.11.3.

**Catalog change:** 0.11.4 moves the library to catalog version 23 the first time it opens it. After that, 0.11.3 and older cannot open the library. Back up `catalog.db` first if you may go back.

## New in 0.11.4

**Fin numbers are read**
- Air Canada paints a number on the tail and the nose gear doors (147, 840); US airlines paint a ship number on the tail and by the cockpit. A number alone on the aircraft, 2 to 4 digits, is now read as its fin. It is never added as a keyword: the review window shows it as "Fin 840" beside the airline.

**The fin table** (Settings → Read aircraft → **Fin numbers**)
- Which registration each airline's fin stood for, and when. Keepsake learns it when you accept a photo with the registration, the airline and the fin read.
- **Learn from tagged photos** fills it from photos already tagged with their registration and airline.
- **Import CSV…** adds a list you made, one aircraft per line: `airline,fin,registration` and, if a fin was reused, `from` and `to` dates (`2019`, `2019-05` or `2019-05-05`). Commas, semicolons or tabs; a header line is skipped. Lines that cannot be kept are listed with the reason.
- **Export to CSV…** writes the table in the same columns, to edit and import again. **Show** lists it; **Remove** deletes a row. Two registrations for one fin at the same time are marked "(two at once)".
- No fin list comes with Keepsake: there is no free source of one.

**A registration from the fin**
- When a photo reads the airline and its fin but no registration, the registration the table gives for the photo's date is offered, labelled "(from Air Canada fin 147, 97%)". It is ticked when there is one answer and the aircraft type the lookup gives is what the photo shows; otherwise it is offered unticked. Its burst gets it too.

**Read aircraft again for a folder or dates**
- Right-click a folder, or a year, month or day → **Read aircraft again**: its aircraft photos are read again, those read before too, so they get their fins. Photos you already accepted or dismissed stay so and do not come back for review; their keywords stay. A tagged photo's fin goes into the table as it is read.
- **Read aircraft** for a folder or dates still reads only photos never read.

**Photos read before 0.11.4**
- They have no fins: use **Read aircraft again** on their folder or dates, then check Settings → Read aircraft → Fin numbers.
- Some fins cannot be read: white or faint digits on a patterned tail (Air Canada's 787 tails) are not found as text. Import those with a CSV line, for example `Air Canada,840,C-FGFZ`.

# Keepsake 0.11.3

Version 0.11.3 reads registrations that used to come out a letter short, and the registration on a plane that fills a large photo. It has everything in 0.11.2.

No catalog change: 0.11.3 opens a 0.11.2 library as it is.

## New in 0.11.3

**A registration missing a letter**
- When a line of text is read less than surely, it is read again in a slightly longer box. Even big, clear letters could lose one in a tight box: C-GFCH on the side of an A320 was read C-GCH, which is no registration, so none was offered. Now it is read C-GFCH.

**A plane that fills a large photo**
- A plane filling most of a large photo was read from the whole photo shrunk to fit, which made its registration too small to find. Now its area is also read on its own, at full size: C-GJYI on the side of an A220 was missed and is now read. It takes a few seconds more on such photos.

**Photos read before 0.11.3**
- Use **Read again**.

# Keepsake 0.11.2

Version 0.11.2 makes Read aircraft better at a plane passing overhead: a burst of photos counts as one shot, and a registration read one letter wrong is checked against aircraft that really exist. It has everything in 0.11.1.

No catalog change: 0.11.2 opens a 0.11.1 library as it is.

## New in 0.11.2

**A burst is one shot**
- The same shot used to be the photos taken within a few seconds either side of one photo. Now it follows a burst from one photo to the next: photos by the same camera and lens, each no more than the same-shot setting after the one before (up to 30 seconds either side).
- Accepting one photo gives its keywords to every ticked photo of the burst.
- The review window says what the burst's photos read, for example "Registration read on 3 of 21 photos (JA02NJ) of this shot", and offers what they read together.

**A registration read one letter wrong**
- When a registration is not a known aircraft, Keepsake checks the registrations one look-alike letter away (W for N, 0 for O, and so on) with adsbdb and, when adsbdb knows none of them, with your Flightradar24 lookup.
- One that is known is offered ticked, for example "JA02WJ (read JA02NJ 95%; Flightradar24 knows JA02WJ)", with what was read beside it unticked.
- Flightradar24 is asked only when **Look up a new registration on its own** is on, or with **Look up aircraft on Flightradar24**. A registration it does not find costs no credits; one it finds costs 2.
- Photos read before 0.11.2: use **Read again** for these checks to run.

# Keepsake 0.11.1

Version 0.11.1 makes Read aircraft better at small registrations, such as one painted under the wing of a plane high overhead. It has everything in 0.11.0.

No catalog change: 0.11.1 opens a 0.11.0 or 0.10.0 library as it is.

## Fixed in 0.11.1

**Small registrations are read again**
- When a registration is only a few pixels high, the box around it could stop short of the last letter, and nothing was offered. Read aircraft now reads small lines a second time with the box made a little longer at each end.
- In marks such as Japan's `JA` followed by two digits, a letter O read where a digit belongs is taken as a zero (also D, Q, I and L), so `JAO2…` becomes `JA02…`.
- Very small letters can still be read wrong (a W read as N, for example). Check a small registration against the photo before you accept it.

# Keepsake 0.11.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.11.0 makes Add route choose OpenSky or Flightradar24 for each photo by the date it was taken.

No catalog change: 0.11.0 opens a 0.10.0 library as it is.

## New in 0.11.0

**Add route chooses where to find each flight**
- **Settings → Read aircraft → Flights from** has a new choice, **Automatic**, and it is the default for new settings. A photo from within your Flightradar24 plan's history is asked of Flightradar24; an older one is asked of OpenSky.
- Add route assumes the plan goes back 30 days. When Flightradar24 says your plan starts later, Add route remembers how far back it really goes, and that photo is asked of OpenSky instead, so it doesn't fail.
- With only one service set up, Add route uses it wherever it can. A photo older than your Flightradar24 plan, with no OpenSky client, says to add one.
- The Add route window says, for each photo, which service its flight came from.
- **OpenSky only** and **Flightradar24 only** are still there. Settings saved by an earlier version keep the service they name: choose **Automatic** once to use it.

# Keepsake 0.10.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.10.0 makes Add route ask OpenSky far less often, and lets you type a flight number to reuse the route your other photos of that flight already have.

No catalog change: 0.10.0 opens a 0.9.0 library as it is.

## New in 0.10.0

**Add route asks OpenSky once per aircraft and day**
- When you pick many photos of the same aircraft, Add route asks OpenSky once for each day they were taken, not once per photo, and finds each photo's flight in that one answer.
- Each question covers one UTC day, the cheapest kind (4 of OpenSky's daily credits): photos either side of midnight make two.
- At OpenSky's daily limit, Add route still waits and then carries on by itself.

**Type a flight number: routes from your other photos**
- In the Add route window, open **Type the flight number** under a photo and type it (`AC856`; `ac 856` and the callsign `ACA856` work too).
- The from and to airports, with their countries, of your other photos tagged with that flight are offered, the route on the most photos first, then the most recent.
- One click adds that route. **Add only Flight …** adds just the flight number and keeps the airports the photo has. Nothing is added until you click, and nothing is looked up online.

# Keepsake 0.9.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.9.0 makes the online features work behind antivirus HTTPS scanning, and shows the licences and credits of everything Keepsake uses.

No catalog change: 0.9.0 opens a 0.8.0 library as it is.

## New in 0.9.0

**Online features work with antivirus HTTPS scanning**
- Keepsake now checks secure connections against the computer's own trusted certificates (the Windows certificate store, the macOS Keychain), as a browser does.
- An antivirus that scans HTTPS (Avast's Web Shield, for example) or a company network that inspects it no longer makes Add route, registration look-ups, Flightradar24, Flickr or Tag with AI fail with "invalid peer certificate: UnknownIssuer".

**Tools → About**
- The version, and the credit each data source and service asks for: Flickr, The OpenSky Network, Transport Canada's register (Open Government Licence – Canada), the FAA register, OurAirports, adsbdb and Flightradar24, each with a link to its page.
- **Licences:** the programs shipped beside Keepsake (FFmpeg, ExifTool, LibRaw, ONNX Runtime, DirectML), then every component built into Keepsake with its licence. Find narrows the list; Show licence opens its text. Works offline.

**Third-party notices in the installer**
- `licenses/THIRD-PARTY-NOTICES.txt` in the install folder lists every component built into Keepsake with its licence text, and the programs shipped beside it.

# Keepsake 0.8.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.8.0 uploads your photos to your own Flickr account and shows what is on that account.

**Before installing, back up your catalog.** 0.8.0 adds two catalog tables, and Keepsake does not back up the catalog before upgrading it. Close Keepsake and copy `catalog.db` to `catalog.pre-0.8.0.db` beside it.

## New in 0.8.0

**Flickr account** (Settings → Flickr)
- Uses your own Flickr API key (a free non-commercial key from Flickr's App Garden).
- **Sign in to Flickr…** opens Flickr's page in your browser; you type back the code it shows. There are also **Test the sign-in**, **Sign out** and **Remove key**.
- The key, secret and sign-in are kept only in Windows Credential Manager or the macOS Keychain, never in a file or the log.

**Upload to Flickr…** (right-click one or several photos)
- Choose who can see them: Public, Friends and family, Friends, Family or Private (the default).
- Check each photo's tags before anything is sent:
  - keywords flattened to their last part (`Aircraft|Registration|C-FEJC` → `C-FEJC`);
  - the camera and lens by default;
  - optional machine tags (`aircraft:registration=C-FEJC`) and parent keywords.
- Remove or add tags for one photo or for all of them.
- Uploads run in the background, one photo at a time. Each photo shows its result, Flickr's errors are explained in plain words, and failed network tries are retried by themselves.
- A photo already on Flickr says so and is not ticked again. JPEG, PNG and TIFF originals go up as they are; RAW and HEIF go up as a full-size JPEG. Originals are never changed.

**Report → Flickr**
- Everything on your Flickr account, read from Flickr (photos uploaded any other way too), as a tree by upload date: year › month › day with counts.
- Each day shows Flickr's thumbnails, each opening its Flickr page; photos uploaded with Keepsake are marked **K**.
- Read when you first open it after starting Keepsake and on **Refresh from Flickr**; nothing about it is kept in the catalog.

# Keepsake 0.7.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.7.0 reads the Canadian and US aircraft registers, fills in a photo's missing route keywords, and lists every flight you photographed.

## New in 0.7.0

**National aircraft registers** (Settings → National aircraft registers)
- Downloads Transport Canada's and the FAA's registers on demand (updated only when they change) and keeps them in the catalog. No owner name of a person and no address is kept.
- Used to identify and tag aircraft: build year, type, maker and transponder code for C- and N- registrations; a misread registration (C-FJ2S) is put right (C-FJZS).
- The inspector shows the register's rows for the photo's aircraft.

**Flightradar24 for new registrations**
- **Look up N new registrations** asks only registrations not looked up yet; optionally done by itself when a photo is tagged with a new registration.

**Add route**
- **The flight in or out the source did not see** (CN-RGY landing from Casablanca, when OpenSky saw only its take-off) is offered first, its other end filled in from the flight number's route (adsbdb).
- **At OpenSky's limit, Add route waits** until OpenSky allows more and goes on by itself; the window says when.

**Fill in route keywords** (right-click photos)
- From a flight number, or from and to airports, adds what is missing: airports, countries and the flight number. What a photo has is never changed.
- Finds the flight number from Add route's flights, from a flight with the same number before and after, or from the number next to the one it flew the other way (AT210 for RAM211B).
- When two flight numbers fly the route (QK893 and QK895), you choose with one click.
- Each photo shows what it had and only what it got.

**Flight report** (Report → Flights)
- Every flight photographed: date, registration, airline, flight, from and to, with its photo count; Find and CSV.

**Airline codes:** Jazz (Air Canada Express, QK), Flair (F8) and WestJet Encore (WR).

# Keepsake 0.6.0

Keepsake is a local-first replacement for Sony PlayMemories Home. It imports camera cards safely, keeps a calendar-first library of photos and videos, and backs it up, all on your own computer. Version 0.6.0 tells you how old each aircraft is and which flight you photographed, from OpenSky or your own Flightradar24 subscription. It includes 0.5.4, which was not released on its own.

## New in 0.6.0

**The aircraft's age**
- For a photo with a registration, the inspector and the viewer's information panel show how old the aircraft is today and how old it was in the photo, worked out when shown.
- **Build years from OpenSky's aircraft database** (Settings → Read aircraft → Build years, a 95 MB download, kept on this computer), or typed once per registration in the inspector (**Aircraft built**). Each photo of it gets `Aircraft|Built|<year>`.

**Add route** (right-click photos → Add route…)
- Finds the flight you photographed: **from and to** (airport codes and countries) and the **flight number**, offered as keywords you tick and accept. Nothing is added until you accept.
- **From OpenSky** (free; by transponder code; history from about 2023) or **from Flightradar24** with your own API subscription (by registration; how far back depends on your plan; its answers are kept 30 days, as its terms require; the keywords you accept stay).
- **A flight the source did not see** (over an ocean) is worked out from the landing before and the take-off after, and offered beside the others for you to choose.
- **Two flights as near the photo:** you choose; the photo's position, when known, decides.
- **Ask again** on a photo, or for all. Accepting a route replaces the route keywords it had.
- **Transponder codes:** from adsbdb, from OpenSky's aircraft database, or typed in the window for an aircraft neither knows. A registration adsbdb did not know is asked again after 30 days.
- **Camera clock on Eastern time, changed for daylight saving:** for a camera that marks every photo UTC−05:00 though its clock is put forward in summer, Add route reads its photos as UTC−04:00 from March to November. The photos are not changed.
- **A photo's time zone** can be set in the window (UTC−12:00 to +14:00): the camera's clock time stays, its UTC time moves; kept in the catalog and the sidecar, never in the photo.

**Look up aircraft on Flightradar24** (Settings → Read aircraft)
- One background job asks your Flightradar24 API about every registration on your photos: its type, airline (from its livery), and transponder code, from its latest flight in the last four weeks. About 2 credits per aircraft found. Kept 30 days; shown in the inspector; its type and airline are offered in Read aircraft; its code lets OpenSky find the aircraft's older routes.

**Faster and steadier**
- **A photo you ask about is read next,** ahead of a backlog of queued photos.
- **The catalog's change log is cut back** after it is written into the catalog (64 MB at most): a long run had left it at 1.4 GB, and every start read through it.

API keys and tokens (OpenSky, Flightradar24) are kept in Windows Credential Manager or the macOS Keychain, never in a file.

## New in 0.5.4 (included; not released on its own)

**Read aircraft**
- **Only the text on the aircraft is read:** an aircraft finder (YOLOX-s) finds the aircraft first, so signs, buildings and a signature are no longer read.
- **A photo you pick always shows what was read.** A photo that got its keywords earlier as another photo's neighbour was read but not listed; now it waits for review like any other. Its keywords stay.
- **"No registration, airline or type was found on this photo"** is said when a read finds nothing.
- **Read again** on each photo in the window, and **Read all again** for all of them (it asks first above 20 photos). A new read replaces the one kept and waits for review.
- The window lists only photos with something to accept.

**Aircraft report**
- It opens on a drill-down, **Airline › Type › Registration**: each airline with its photos; open it for its types, and a type for its registrations, each with its count. Expand all, Collapse all and Find. A line opens exactly its photos. The CSV has the same lines.

**Fixes**
- **The app was slow** when raw files without a built-in preview had faces, tags or aircraft asked for them: their thumbnails were tried again every 15 seconds without end. They are now tried once.

## New in 0.5.3 (included)

**Aircraft report** (Tools → Report → Aircraft)
- How many aircraft photos you have (and how many distinct shots, with copies in other folders counted once), how many airlines, types and registrations are named on them, and how many reads are waiting for review.
- Aircraft photos by year.
- One table each for **airlines**, **types** and **registrations**, most photos first, with Find: photos, registrations, main airlines and types, and the first and last day seen. Click a name to see its photos.
- **Export to CSV…** for Excel.

**Read aircraft reads more**
- **Distant aircraft:** when an airline's name is read but no registration, the fuselage around the name is read again at full size (a registration 15 pixels high is now found).
- **Letters misread as digits** in a registration are put right (`00-SFO` → OO-SFO), and a capital I misread as a small l (`El-EWR` → EI-EWR).
- **An Airbus model written alone** (`A330-200`) is its type.
- A painted type said less exactly ("Boeing 787 Dreamliner") agrees with the registry's ("Boeing 787-9") and stays ticked.
- **A same-shot slider** (default 10 seconds) sets how close in time photos must be to get the same keywords; **Tag with AI** gives its tags to identical photos within it (same camera and lens).

**Fixes**
- Right-click a month with fewer than 31 days → Read aircraft, Tag photos or Find duplicates no longer gives a "not a date" error.
- The Read aircraft window no longer stays on "Reading…" with hundreds of photos: only the photos on screen get thumbnails and neighbours.

Photos read before 0.5.3 keep their saved reads; to apply the new reading to them, right-click → Read aircraft on those photos (reading a whole folder skips photos already read).

## New in 0.5.2 (included)

**Read aircraft**
- **Look registrations up online** (Settings → Read aircraft; off until you turn it on): each registration read is looked up once at the free adsbdb.com. Only the registration's text is sent, never a photo. The type and airline it knows are offered in the review window, marked "(adsbdb)"; a painted type it disagrees with is offered unticked. Aircraft no longer flying may be unknown there.
- **The same plane's other photos:** after you accept a photo's registration with its airline or type, the window offers them to your other photos of that registration that lack them (**Add to N photos**).
- **The rest of a burst:** photos taken by the same camera within 10 seconds that look alike (On-device AI's comparison) are ticked under the photo, and get the same keywords when you accept.
- **Names partly hidden** by an engine or a wing are read (Air Transat as `trainsa`), and a registry's company name counts as the airline ("Emirates Airline" → Emirates).

**Fixes**
- The filters at the top could leave the grid empty: the work that marks the photos on screen held the library up. It now runs on its own.
- Photos that cannot be rendered are no longer tried again every time they are on screen.
- **Show in Explorer** works for photos on a network drive, and **Open in** hands them over by drive letter (`Z:\…`), so Topaz Photo opens them. If Topaz Photo is already open, Keepsake says so: close it and choose Open in again.

**Upgrading from 0.5.1:** the first time 0.5.2 or later opens your library it updates the catalog (schema 17). Older versions cannot open it after that, so install the same version on every computer that opens the library.

## New in 0.5.1 (included)

**Read aircraft: you decide what is kept**
- Every Read aircraft (the photos you pick, the viewer, a folder, a year, month or day) opens a review window in the middle of the screen. Photos appear as they are read.
- Three sliders set how sure a **registration**, an **airline** and a **type** must be to be offered. Moving one re-sorts every photo at once (nothing is read again), and they are remembered.
- Each photo shows what was found, ticked, with how surely it was read, and what was read below your levels. Untick mistakes, then **Accept**, **Dismiss**, or **Accept all shown**. Nothing becomes a keyword until you accept it.

**Read aircraft reads more**
- Registrations painted under the wing (upside down in a photo from below) are read.
- Painted types read a little less clearly (`Boeing 777-300ER`) are kept.
- Airlines that no longer fly are known, for older photos: Jet Airways, Air Berlin, Kingfisher, Germanwings, Monarch, Thomas Cook, Virgin America, US Airways, Continental, Northwest.

**Also**
- The sidebar tree keeps its place after a right-click action and over a restart.

Photos read by Read aircraft before 0.5.1 keep their keywords; to review them in the window, read them again (a folder or dates does this by itself for photos read before).

**This release is for Windows 11 (x64 and ARM64).** macOS will follow in a later release.

## Install

Download the installer for your PC:

| PC | File |
|---|---|
| Most PCs (Intel or AMD) | `Keepsake_0.5.3_x64_en-US.msi` or `Keepsake_0.5.3_x64-setup.exe` |
| ARM PCs (Snapdragon) | `Keepsake_0.5.3_arm64_en-US.msi` or `Keepsake_0.5.3_arm64-setup.exe` |

The installers are **not code-signed yet**, so Windows SmartScreen may warn you. Click **More info → Run anyway**.

Everything Keepsake needs is included: FFmpeg, ExifTool and LibRaw. Keepsake connects to the internet only when you ask it to: to download an AI model you turn on in Settings, or to send a photo's small preview to Claude, ChatGPT or Gemini (Tag with AI, Ask in Edit suggestions).

**Upgrading from 0.1.0:** the catalog is updated the first time 0.5.2 opens your library; older versions cannot open it after that.

## New in 0.5.0 (included)

**Your existing folders**
- **Add a folder in place**: photos you already have are catalogued where they are, read-only. Large folders fill in as they are read and resume if stopped; full checks run in the background. **Scan again** (right-click a folder) finds new, changed and removed files.
- **By folder**: the sidebar shows your drives and folders as they are on disk, beside the calendar's years, months and days, each with its count. The tree keeps its place and comes back where you left it.
- **Every card imports by itself** into year › month › day, if you turn it on.

**Browsing**
- Thumbnail sizes (Small, Medium, Large), much faster thumbnails from a network drive, and thumbnails that stay when the cache is full.
- Select many items (tick-boxes, Select mode, drag a rectangle) to edit them together.
- The viewer: a zoom slider, faster zoom, previous and next, and an information panel with every metadata tag.
- **Show in Explorer / Finder**, and **Open in…** with several programs per file type (for example Photoshop and Topaz Photo).
- **Report** (Tools): your photos, videos and space by year, month, camera, lens, file type and drive; rows open their photos; export to CSV.

**AI, on this computer**
- **Tag photos**: tags such as Beach, Dog or Sunset from what a photo shows, for a folder, a date or everything, searchable like keywords.
- **Duplicates**: near-identical RAW photos of one day, grouped, so you can mark the keeper. Nothing is deleted.
- **Name and find**: name a face, and Keepsake suggests the other photos that person is in, across the years. You confirm each.
- **Read aircraft**: the registration, airline and type painted on aircraft, as keywords, for picked photos, a folder or dates.

**AI you ask for, from the cloud** (your own API key; you pay the provider)
- **Tag with AI**: Claude, ChatGPT or Gemini tag the photos you pick. Only a 1024-pixel preview is sent, never the original; the inspector shows which AI gave each keyword.
- **Edit suggestions** (right-click a photo): Keepsake measures the photo (brightness, highlights, shadows, contrast, colour, noise, sharpness, a tilted horizon) and lists what to improve, with the steps in Photoshop and in Topaz Photo. **Ask** an AI for advice that takes in what the photo shows. **Open in Photoshop** or **Open in Topaz Photo** from the same window.

## Also in Keepsake (since 0.1.0)


**Import cards safely**
- Insert a Sony card and Keepsake recognises it, even in another reader, and shows what is new since the last import.
- Import to two drives at once:
  - every copy is checked (BLAKE3) before it gets its final name;
  - files are renamed by template;
  - presets save your usual destinations;
  - live thumbnails come straight from the card.
- **SAFE TO FORMAT** appears only when every item is verified on two separate disks.
- An interrupted import (a pulled card, a crash, Stop) resumes where it left off and never leaves half-written files.

**Browse a large library**
- A calendar (years, months, days), a grid and a details table. They stay smooth at 300,000 items.
- Search by words, date, camera, lens, type and rating.
- Ratings, colour labels, comments and keywords are saved in standard XMP sidecars. Keepsake reads existing Lightroom and digiKam sidecars and keeps their other fields.
- Items on unplugged drives keep their thumbnails, marked offline.

**View**
- A full-screen viewer:
  - photos zoom to 100%, with RAW files decoded at full size;
  - RAW + JPEG pairs switch with R;
  - videos have frame stepping and the camera's timecode.
- Open any item in another application (Ctrl+O), set per file type.

**Fix times**
- Correct a camera clock for a whole shoot: pick a photo, enter the right time, check the preview, apply. Only the sidecars change.

**Back up and verify**
- Incremental, verified backups to another drive, with a copy of the library.
- Verify a drive at any time.
- A history of every backup and check, with the date each drive was last verified.

**Settings, logs and help**
- Settings cover the cache location and size, workers, Open in applications and import presets.
- Logs and crash reports stay on your computer. **Settings → Copy diagnostic report** gives you a text to paste into a bug report; your home folder is shown as `~`.

**Command line**
- `keepsake` imports, verifies, searches, shifts times, backs up and rebuilds the catalog. Every command has `--json`. See `docs/CLI.md`.

## Your files are safe

- Keepsake **never modifies, moves or deletes your original photos and videos**. Edits go into XMP sidecars and the library.
- Cards and read-only drives are never written to. Tests lock them at the operating-system level and check every file is byte-for-byte unchanged.
- Every place Keepsake writes to disk is listed, with its test, in `docs/SAFETY.md`.

## Known limits

- **Windows only** in this release. The Mac version is built and tested automatically but not packaged yet.
- **Unsigned installers** (see Install).
- On ARM PCs, LibRaw (full-size RAW) runs as an x64 program under Windows' emulation. It works, a little slower.
- Cameras that only connect over MTP (no card over USB) are not supported yet; use a card reader.
- Full-size HEIF viewing is untested: we have no HEIF sample files yet.
- The AI features run on the graphics card where they can (DirectML), else the processor; their models are downloaded once when you turn them on.
- Noise and focus in Edit suggestions are judged from a small preview, so they are rough.
- Not yet included (planned): trimming and joining clips, export, the map view, a People screen, slideshows.

## Licences

Keepsake runs these programs as separate processes; they are not built into Keepsake. Their licences are in the install folder:
- **FFmpeg**: LGPL v3 (`licenses\FFmpeg-LICENSE.txt`).
- **LibRaw 0.22.2**: LGPL 2.1 or CDDL 1.0 (`libraw\`).
- **ExifTool** by Phil Harvey: the same terms as Perl.
