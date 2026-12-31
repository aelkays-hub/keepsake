// Tools → Help: how-to topics and the keyboard shortcuts. Pure data and a
// search over it (unit-tested). Each topic says where things are in the app;
// keep it in step with docs/SPEC.md.

export interface HelpTopic {
  id: string;
  title: string;
  steps: string[];
}

export const HELP_TOPICS: HelpTopic[] = [
  {
    id: "import-card",
    title: "Import a camera card",
    steps: [
      "Insert the card (or connect the camera over USB). The import window opens and shows the items not yet in your library, grouped by day.",
      "Pick the items, a destination (or a preset) and the file-name template. Turn on a second destination to keep two copies.",
      "Click Import. Every copy is read back and checked. The card is reported safe to format only after two checked copies.",
      "Nothing on the card is changed or deleted.",
    ],
  },
  {
    id: "auto-import",
    title: "Import every card automatically",
    steps: [
      "Open Settings → When a card is inserted and choose Copy new photos and videos automatically.",
      "Choose where to copy to and the folder layout (for example year › month › day).",
      "The import window then starts by itself when a card is inserted, and closes 5 seconds after a good import (Keep open stops that).",
    ],
  },
  {
    id: "add-folder",
    title: "Add photos already on your computer or NAS",
    steps: [
      "Open Tools → Folders and, under Add a folder, pick the folder.",
      "It is catalogued where it is: nothing is copied, moved or changed, and nothing is written into the folder.",
      "Its items appear while it is read. Right-click a folder in the sidebar's folder tree → Scan again to pick up new, changed or removed files.",
    ],
  },
  {
    id: "browse",
    title: "Browse by date, folder, aircraft, face or subject",
    steps: [
      "Use the five buttons above the sidebar tree: By date, By folder, By aircraft, By face, By subject.",
      "Click a line to open its photos; click the arrow only to open or close it. With the keyboard, → opens or goes in and ← closes or goes up.",
      "Switch the main view with Ctrl+1 (calendar), Ctrl+2 (grid) and Ctrl+3 (details).",
    ],
  },
  {
    id: "subjects",
    title: "Explore photos of anything else: animals, places, sunsets",
    steps: [
      "Click By subject above the sidebar tree. It holds the photos and videos with no aircraft and no people, in groups such as Animals and Nature. Open a group for its subjects, then years and months.",
      "A photo of a sunset over the sea is under both Sunset and Sea.",
      "Not sure holds the photos Keepsake could only guess at, by its guess. No subject yet holds the rest; right-click a date → Tag photos to have them looked at.",
      "To correct photos, select them in the grid and drag them onto the right subject. They get it as a keyword, and Keepsake's own guesses no longer place them.",
      "An animal you named like a person, such as monkey or dog, is under Animals.",
      "Keywords you added that are none of these subjects are under My keywords.",
    ],
  },
  {
    id: "search",
    title: "Search and filter",
    steps: [
      "Press Ctrl+F (⌘F on a Mac) or click the search bar above the grid.",
      "Type free text, or filter by date range, camera, lens, type (photo, video, RAW) and minimum rating.",
    ],
  },
  {
    id: "rate",
    title: "Rate, label, comment, add places and keywords",
    steps: [
      "Select one or more items. Press 1 to 5 for stars (0 clears), and 6 to 9 for the Red, Yellow, Green and Blue labels.",
      "Use the inspector (Ctrl+I shows or hides it) for comments and keywords. Every edit applies to the whole selection.",
      "Country, City and Place name in the inspector say where photos were taken. Select many photos to fill them in at once. Press Enter to save; empty a field to clear it. To find the photos again, pick the place under Tag in the search bar.",
      "A big place, such as an airport, can have spots. With a Place name filled in, a Spot field shows under it: pick one from the place's list, or type a new one, which joins the list. When a photo gets another Place name, its spot is taken off.",
      "Edits are written to XMP sidecar files; the original file is never changed.",
    ],
  },
  {
    id: "view",
    title: "View photos and videos",
    steps: [
      "Double-click an item or press Enter. Esc closes the viewer and F switches to full screen.",
      "Zoom with + and −, the mouse wheel or the zoom bar; Z switches between Fit and 100%. R switches a RAW + JPEG pair between its two files. I shows the information panel.",
      "Videos: Space plays, , and . step one frame, J and L jump one second.",
    ],
  },
  {
    id: "time-shift",
    title: "Fix the time on photos from a camera with the wrong clock",
    steps: [
      "Select the photos and press Ctrl+T.",
      "Pick a reference photo, enter the time it really was, and check the offset on the preview.",
      "The corrected time is written to the XMP sidecars, never to the original files.",
    ],
  },
  {
    id: "open-in",
    title: "Open an item in another program",
    steps: [
      "Press Ctrl+O to open it in the default program for its type, or right-click → Open in for the others.",
      "Choose the programs for each file type in Settings → Open in.",
      "Right-click → Show in Explorer (Finder on a Mac) opens the folder with the file selected.",
    ],
  },
  {
    id: "backup",
    title: "Back up your photos and videos",
    steps: [
      "Open Tools → Backup → Photos and videos, choose a destination and start the backup. It copies the picture and video files, and the database. Only what is new is copied, and every copy is checked.",
      "Click Verify now on a backup at any time to re-read every file and compare it with the catalog. Missing, damaged or changed files are listed.",
    ],
  },
  {
    id: "database-backup",
    title: "Back up only the database: names, tags and dates",
    steps: [
      "Open Tools → Backup → Database only and choose a folder, best on another drive. Keepsake then copies its database there once a day while it is open. Your photos and videos are not copied.",
      "Choose there how often, and how many to keep. At first that is the last 7 days, then one a week for 4 weeks. If you choose once a week, it is the last 7 weeks, then one a month for 4 months. Back up database now makes one at once.",
      "To go back, click Restore… beside a date. Your database as it is now is kept first, and Keepsake restarts by itself.",
      "If the drive is not connected, Keepsake tells you and backs up when it is.",
    ],
  },
  {
    id: "duplicates",
    title: "Find duplicates",
    steps: [
      "With On-device AI turned on, right-click a year, month or day in the sidebar → Find duplicates, or open Tools → Duplicates for every day already analysed.",
      "Keepsake suggests groups of near-identical shots taken within seconds of each other. Move the slider, Taken within, if it finds too few or too many. You decide: tick Keep on one photo or several, then save with the button under the group. The others are marked not kept.",
      "Clicking a photo only shows it, big on the right, with its tags, rating and the rest to edit.",
      "Tick Hide duplicates in the library, or Hide duplicates in the library's toolbar, to see only the ones kept. Untick it to see them all again.",
      "Undo takes a group's marks off. Take these marks off does it for photos marked not kept earlier that are not duplicates of anything kept.",
      "Your photo files are never changed, moved or deleted, and Burst videos still use every photo.",
    ],
  },
  {
    id: "ai",
    title: "Tag photos by what they show, on this computer",
    steps: [
      "Turn on Settings → On-device AI.",
      "Right-click a year, month, day or folder in the sidebar → Tag photos. It runs in the background; Stop and Hide are in its window.",
      "The tags are found by Search, and shown in the inspector under Tagged with AI.",
    ],
  },
  {
    id: "faces-find",
    title: "Faces: find the faces in your photos",
    steps: [
      "Turn on Settings → On-device AI, then Settings → Recognise faces. The first time, it downloads two face models.",
      "Click Search all to search the photos already in your library. Wait for Every photo is searched.",
      "New photos are searched by themselves after each import. After adding a folder, click Search all again.",
      "This only finds faces; you name them. Everything runs on this computer: no face is sent anywhere.",
    ],
  },
  {
    id: "faces-match",
    title: "Faces: match new photos to people you have named",
    steps: [
      "After an import, once the new photos are searched for faces, Keepsake says how many look like people you have already named. Click Match faces, or open Tools → Match faces at any time.",
      "Each person is shown with the faces that look like them. Click any face that is wrong: it gets a ✕. Not sure? Click Show picture under it.",
      "Click Confirm under one person, or Confirm all at the top for everyone. You have 2 seconds to click Undo (or press Esc).",
      "A face with a ✕ is not offered as that person again. Look again compares the faces that are left, also with those just confirmed.",
      "Very small faces are not compared, and new people have to be named first: use Tools → Report → Faces.",
    ],
  },
  {
    id: "faces-name",
    title: "Faces: name many faces at once",
    steps: [
      "Open Tools → Report → Faces and go to Faces with no name. Faces that look alike are in groups.",
      "Untick any face that is not that person. Not sure? Click Show picture under a face to see the whole photo, then Back to report.",
      "Type the name in the box and click Name. For strangers, click Don't know them: they leave this list. Not a face is for things that are not faces, and hides them for good.",
      "For 2 seconds nothing is saved: click Undo (or press Esc) if it was a mistake.",
      "Faces like no other are under Not grouped, newest first. Tick the ones of one person and name them the same way.",
      "Click Group again to group the faces that are left.",
      "To take back Don't know them, open the photo, press P, click the face and choose Put back with the faces with no name.",
    ],
  },
  {
    id: "faces-person",
    title: "Faces: find every photo of one person",
    steps: [
      "Right-click a photo the person is in → Name and find…",
      "Pick their face, type their name and click Name and find. Your photos are searched for that face.",
      "If what is picked is a hand or something else, click Not a face: it is hidden for good. You have 2 seconds to Undo. When checking the faces found, click the wrong ones first.",
      "Click any face that is not them, then Confirm. Move the slider to Looser to be offered more faces, or to Stricter for fewer mistakes.",
      "To correct mistakes afterwards, click Check …'s faces (with their name) once the faces are confirmed: the least alike come first. Click the wrong ones, then Remove.",
      "Their photos are now under By face, above the sidebar tree.",
    ],
  },
  {
    id: "names",
    title: "Names: correct a name in every photo at once",
    steps: [
      "Open Tools → Names. Everyone you have named is listed, each name in a box; type in Find to shorten the list.",
      "Correct one or more names in their boxes, then click Save changes. You have 2 seconds to click Undo (or press Esc).",
      "The new name is put in the tags and the sidecar of every photo that person is in, and in By face, search and their face video. Your photo files are not changed.",
      "One person under two spellings? Give one the other's name and tick that they are the same person: they are joined, for good.",
      "For someone with thousands of photos it takes a while and you can go on working. If Keepsake is closed first, it finishes the next time it is open.",
    ],
  },
  {
    id: "place-locations",
    title: "Place locations: put photos on the map by their place name",
    steps: [
      "Give photos a Country, City and Place name in the inspector first. Then open Tools → Place locations.",
      "Places are listed by country, then city, then place. Type in Find a place to see only those with these words in their name, city, country, address or spots. Choose List by what to do next to see together the places to check, or those not found.",
      "Untick any place you do not want looked up, then click Look up. Only the names of the places, or their address if you gave one, are sent to OpenStreetMap, one at a time; it is free. Each place is looked up once and remembered.",
      "Click Edit… on a place to give it an address, which is looked for instead of its name, or to change its country, city or place name. A new name goes on every photo and video that has the place. A new city changes only that place; tick the box to change the city's other places too, such as when the city was misspelled.",
      "In Edit…, choose Public or Private. A private place is never looked up online, its location stays in Keepsake and out of the sidecar files, and on Flickr it is only its city and what you call it, such as Home or Alice's Home (Called on Flickr, in Edit…). Places with “home” in them are private until you choose Public.",
      "To put a private place on the map, click Coordinates… and paste its spot, then Save. A location the camera wrote inside a photo file stays in that file.",
      "Compare what was found with your own words. Show on map opens the spot in your browser. Click Accept if it is right, or Coordinates… to paste better ones from a map. No location leaves the place out.",
      "Click Save to give the photos their location. It goes in Keepsake's library and the sidecar files; your photo files are not changed, and a location saved by the camera is kept.",
      "Added photos to a place later? Open the screen again and click Save. To take locations off again, click Take off on the place, then Save.",
      "Is a place or address not found, but you know it is right? Click Confirm address…, check or type the address, and click This address is right. Add its coordinates too if you want its photos on the map.",
      "Click the number of photos beside a place, or the name of a spot under it, to see those photos. Back to place locations returns to the same place.",
      "Click Spots… on a place to list the spots within it, or to rename or remove one on all its photos. Paste a spot's coordinates beside its name to put its photos there instead of where the place is, then click Save at the top. A spot without coordinates has the place's location.",
      "Place search settings, at the bottom, turns the online search off or uses another one.",
    ],
  },
  {
    id: "faces-split",
    title: "Names: split one name into several people",
    steps: [
      "For faces named together, such as The kids. Open Tools → Names and click Split… beside the name, or right-click it under By face → Split into people….",
      "First come the faces that look like people you have already named, with that name filled in. Then come groups that look alike.",
      "Untick the faces that are not that person. Not sure? Click Show picture under a face. Type the right name and click Name; you have 2 seconds to click Undo (or press Esc).",
      "After naming a few of each person, click Sort again: more of their faces are found.",
      "If a group mixes two people, move the slider to Stricter and click Sort again.",
      "Only those faces change their name: other people in the photos keep theirs, and your photo files are not changed.",
    ],
  },
  {
    id: "faces-primary",
    title: "Faces: the primary face, who a photo is mostly of",
    steps: [
      "Each photo can have one primary face: the most prominent one, by its size, where it is in the picture and whether it looks at the camera. The other faces are secondary.",
      "When the faces are too close to call, as in a posed group, nobody is primary.",
      "To see a person's own photos, click By face, right-click their name → Show where they are the primary face.",
      "To see or change it, open a photo and press P: the primary face has a ★. Click a face, then Make primary or Make secondary.",
      "Choose the primary face automatically, in the same menu, takes your choice back.",
    ],
  },
  {
    id: "face-video",
    title: "Faces: make a video of how a person has changed",
    steps: [
      "Name the person in your photos first. Then click By face, right-click their name → Make a face video…",
      "It uses the photos in which they are the primary face. Choose All photos next to Use to include the others, such as group photos.",
      "Keepsake picks the best photo of each day; of photos nearly as good, the one posed most like the pictures beside it. Click a day to use another photo, or to leave that day out.",
      "A day marked ◌ has a small face in its photo, which will look soft. Choose another photo, or Leave them out for all of them.",
      "Photos with no date are in their own panel, sorted by the date you entered for them (Tools → Report → No date), which is shown under each. Drag the ones you want into the Film strip, oldest first: they come before the first dated day. Or drag one in between two dated days.",
      "Drag a dated day to move it. Back to date order undoes that.",
      "Set the dates with From and To, and how long each day shows with the slider.",
      "Even out the light keeps the video from flickering between dark and bright days. Untick it to have each photo exactly as it is.",
      "Show soft photos smaller is for old photos with a small face: enlarged to fill the video they would be a blur. For a sharp picture, scan the print again at 600 dpi or more.",
      "Choose the Size: HD, or 4K for a big or sharp screen. 4K takes longer and the file is bigger; faces that are small in their photo do not get sharper.",
      "Click Make video and choose where to save it.",
    ],
  },
  {
    id: "face-video-years",
    title: "Faces: a video with one photo a year, or of one year",
    steps: [
      "Open the person's face video, and next to Pictures choose One a year, or Every day of one year.",
      "One a year takes each year's best photo, from the same time of year where there is one. Automatic uses the time of year most years have; choose another month next to Time of year.",
      "For Every day of one year, choose the year next to it.",
      "Click a year or a day to use another photo, or to leave it out.",
      "Photos with no date are used once you give them one, even just a year: Tools → Report → No date. For a picture of an old picture, the date you typed counts, not the day it was copied.",
      "Click Make video. One a day brings back the video of every day, as you left it.",
    ],
  },
  {
    id: "burst-video",
    title: "Make a smooth video from a burst",
    steps: [
      "Open Tools → Burst videos. Keepsake lists the bursts in your library, newest first; choose Aircraft, People or Other.",
      "Click a burst, then Flip through to see its photos one after another.",
      "Click a photo that spoils it, then Leave this photo out.",
      "Choose the speed: 2× speed, 1.5× speed, Real speed, Half speed or Quarter speed.",
      "Choose the Size: HD, or 4K for a big or sharp screen. 4K takes about twice as long to make.",
      "Hold it steady evens out how the camera moved, so a plane does not jump about in the frame. The video shows a little less than the whole photo for this. Where a plane moves past a town or trees, the two are moved apart so that the plane keeps its shape. Untick it to show the photos whole, edge to edge.",
      "Tick Play in reverse to run the photos from the last to the first.",
      "Choose a Sound if you like: Airliner passing, Jet landing close by, Air show jet, Propeller airliner or Propeller plane, or My own sound… for a sound file or a video of yours. Listen plays a few seconds of it. It is an effect, not the sound of that plane. Its loudest moment is in the middle of each burst, and it runs forwards also in reverse.",
      "Click Make burst video and choose where to save it. Keepsake makes the pictures in between so that it runs smoothly.",
      "For several bursts in one video, tick them in the list. They show above it, oldest first: drag them into the order you want, then click Make one video of these. Speed, Size, Play in reverse and Sound are there too, and Hold it steady counts for all of them. Play in reverse turns the whole video around: the last burst plays first, each from its last photo to its first; the numbers show when each one plays.",
      "A camera set to bracketing saves each press of the shutter three times. Those copies count as one photo, so a slow run of them is not listed as a burst.",
      "It uses every photo of the burst, also those marked not kept in Duplicates, and changes none of your choices there.",
    ],
  },
  {
    id: "aircraft-video",
    title: "Make a video of aircraft over the years",
    steps: [
      "Open Tools → Aircraft videos. Choose One aircraft, An airline or A type, then click one in the list; type in Find to shorten it. For an airline, Type narrows it to one type of aircraft.",
      "Keepsake shows one picture of each day for one aircraft, or one of each aircraft for an airline or a type. Change that at Pictures: a year, or a day.",
      "It picks the best photo of each: sharp, well lit, the whole aircraft in it, and only one aircraft. Photos you gave stars go first.",
      "Click a picture to use another photo, or to leave it out. Drag a picture to another place, or choose Order: By date, or By type and registration.",
      "Set how long each picture shows, and choose the Size: HD, or 4K for a big or sharp screen. Untick Write which aircraft it is to leave out the line of text.",
      "Click Make video and choose where to save it. Every aircraft is about the same size and in the middle. It is never turned around, so some face left and some right.",
      "Your changes are kept for the next time.",
      "A photo needs a date and one registration to be used. Not used: shows how many have no date, and how many have two registrations. Click either to see those photos in the library and correct their tags or date, then Back to aircraft videos.",
    ],
  },
  {
    id: "face-video-missing",
    title: "Faces: a day is missing from the face video",
    steps: [
      "Next to Use, choose All photos: with Primary face only, a day with no photo mostly of them is not shown.",
      "Check that the day is not left out, and that From and To take it in. Put back all days brings back the days left out.",
      "Open Settings → Recognise faces. If Search all shows photos still to search, click it and wait.",
      "Open Tools → Report → Faces and name the person's faces from that day. Only named faces are used, not faces that were just found.",
      "Check the name: two spellings (for example Sam and Sam B) are two people, each with a video of their own.",
      "Close the face video window and open it again.",
    ],
  },
  {
    id: "aircraft",
    title: "Aircraft: read the registration, airline and type",
    steps: [
      "Turn on Settings → Read aircraft. The first time, it downloads its models.",
      "Optional: turn on Look registrations up online there, to be offered the airline and type of each registration. Only the registration is sent, never a photo.",
      "Right-click one or more photos → Read aircraft. It runs on this computer.",
      "For a whole folder, year, month or day, right-click it in the sidebar → Read aircraft. This reads its photos tagged Airplane, Helicopter or Airport, so use Tag photos on it first.",
      "What was read waits in the review window: nothing is kept until you accept it.",
    ],
  },
  {
    id: "aircraft-review",
    title: "Aircraft: review what was read",
    steps: [
      "The review window opens after Read aircraft. To open it again, right-click the same photos → Read aircraft.",
      "Untick anything wrong, then click Accept. Dismiss keeps nothing for that photo.",
      "Nothing offered? Lower the Registration, Airline or Type slider to see what was read less surely.",
      "Accept all shown accepts what is ticked on every photo in the window, so check the ticks first.",
      "What you accept becomes keywords. The photos are then under By aircraft and in Tools → Report → Aircraft.",
    ],
  },
  {
    id: "aircraft-ai",
    title: "Aircraft: ask an online AI about a registration that cannot be read",
    steps: [
      "Save a key for Claude, ChatGPT or Gemini in Settings → Tag with AI. That company charges you for each photo.",
      "Right-click one photo → Read aircraft with Claude (or ChatGPT, or Gemini). A full-size copy cropped to the aircraft is sent to that AI.",
      "Type a hint if you know something, such as the airline or where the registration is painted.",
      "Keep Search online ticked to let the AI look the markings up on the web. The photo is not used in that search.",
      "The answer waits in the review window. A registration the AI worked out rather than read is unticked unless its lookup matches the photo: check it before you accept it.",
    ],
  },
  {
    id: "aircraft-fill-in",
    title: "Aircraft: find the photos still to identify",
    steps: [
      "Open Tools → Report → Aircraft and look at To fill in.",
      "Nothing named opens the aircraft photos with no airline, type or registration. No flight opens the photos from 2023 on that have a registration but no flight.",
      "Right-click a photo → Show its day (Ctrl+D) to see what else you shot that day. Back to aircraft returns to where you were.",
      "Read the photo, add its route or type its keywords. It is marked done and leaves the list when you move on.",
    ],
  },
  {
    id: "aircraft-route",
    title: "Aircraft: add the flight number and route",
    steps: [
      "In Settings → Read aircraft, turn on Look registrations up online and Find the route online. Then save an OpenSky API client (free) or a Flightradar24 API token (paid).",
      "Accept a registration for the photos first: the flight is found from it.",
      "Right-click the photos → Add route… The aircraft and the photo's day are sent to that service, never the photo.",
      "Check the flight and its time, untick what is wrong and click Accept. When two flights fit, choose one first.",
      "No flight found? Check the photo's Time zone in that window, or type the flight yourself. OpenSky's history starts in about 2023.",
      "Already have a flight number or an airport on some photos? Right-click them → Fill in route keywords adds what is missing.",
      "Tools → Report → Flights lists every flight you photographed.",
    ],
  },
  {
    id: "flight-matching",
    title: "Aircraft: match photos to flights with a program outside Keepsake",
    steps: [
      "Open Tools → Flight matching → Export and click Export… to save a list of your aircraft photos, with their exact times, as a CSV file.",
      "Match that file against flight data outside Keepsake. Keepsake does not do this step.",
      "Under Import, click Choose file… and pick the file that came back. You see what it would do before you import it.",
      "Under Review, check each match, then Accept or Reject it. Accepting adds its keywords; where it disagrees with yours, both are shown first.",
      "Show its day opens the other photos of that day.",
    ],
  },
  {
    id: "flight-blanks",
    title: "Aircraft: fill in missing flight numbers, airports and airlines from a file",
    steps: [
      "Open Tools → Flight matching → Missing details. It counts the aircraft photos with no flight number, From, To or airline.",
      "Click Save as CSV…. Each photo is one line with its id and what is known; what is missing is blank.",
      "Complete the blanks in a spreadsheet or another program. Keep the photo_id column as it is. Airports can be YYZ or CYYZ.",
      "Click Choose file… and pick the completed file. You see how many blanks it would fill, and any line it cannot use.",
      "Click Fill in. Only blanks are filled: what a photo has already is never changed. You can choose the same file again later to add more.",
    ],
  },
  {
    id: "no-date",
    title: "Photos with no date: sort them by who and how old",
    steps: [
      "Open Tools → Report → No date. Each person on the left has the photos they are the main person in. The first time, Keepsake looks at how old the faces look, on this computer; you can use the page meanwhile.",
      "A person's photos go from younger to older: Baby or toddler, Child, Teenager, Young adult, Adult, Older adult. It is a guess from the face, and it is often wrong for adults a few years apart.",
      "To see a photo whole, click Show picture on it or double-click it. Back to report (or Esc) comes back to the same place.",
      "Beside the opened photo you can change who is in it, its keywords, rating, label, comment and date. For several at once, tick them and click Edit tags and names….",
      "In the wrong place? Tick the photos and choose an age under Put in…. As they look goes back to the guess.",
      "Know when they were taken? Tick them, type a year (1987), a month (1987-06) or a day (1987-06-12) and click Set date. They move to Dated by you, in order.",
      "People together has the photos where nobody is the main person, by who is in them. Nobody named has the rest, grouped by what they look like.",
      "The date is kept in your library. The photo file never changes, and the calendar still shows the photo as having no date.",
    ],
  },
  {
    id: "pictures-of-pictures",
    title: "Pictures of pictures: find them and add the real date",
    steps: [
      "Open Tools → Report → Pictures of pictures. To check lists the scans, and the photos that look like a print, a framed photo or an album page.",
      "Type when the original was taken in the box under a picture and press Enter: a year (1987), a month (1987-06) or a day (1987-06-12). That also confirms it.",
      "For several at once, tick them, type a date if they share one, and click They are. Click They are not for the others.",
      "Confirmed lists those that are, the ones with no date first. Not one lists the others; Check again puts ticked ones back.",
      "Keepsake missed one? Select the photo and click Picture of a picture in the inspector.",
      "The date is kept in your library. The photo file and its own date never change.",
    ],
  },
  {
    id: "flickr",
    title: "Upload to Flickr",
    steps: [
      "Sign in to Flickr in Settings → Flickr.",
      "Select photos, right-click → Upload to Flickr…, and choose who can see them.",
      "Location as tags adds the spot, place name, city, province or state, and country. Location in the description says where the photo was taken, with coordinates. Untick either to leave it out; you can also change the text and tags of each photo.",
      "Show on Flickr's map puts the photo at its coordinates on the map of its Flickr page. Photos of a private place, or without coordinates, are left out. Flickr first asks you to choose who can see your locations. For photos uploaded earlier, use Put photos on the map in Tools → Report → Flickr.",
      "A photo from a private place shows only its city, province and country, and what you call the place, such as Home. Its coordinates, spot and address are never sent, and a location your camera saved is taken out of the copy that goes to Flickr.",
      "For group suggestions, first open Tools → Report → Flickr → Groups and click Download my groups. Do it again now and then, as you add photos to groups.",
      "Then choose Public in the upload window. Under each photo are the groups it fits, with the tags that say so. Tick the ones you want, or pick Another group….",
      "Once a photo is uploaded, it goes in the groups you ticked. Some groups have an admin check it first. When a group takes no more for now, the window says so.",
    ],
  },
  {
    id: "report",
    title: "See how much your library holds",
    steps: [
      "Open Tools → Report for photos, videos and disk space by year, month, day, camera, lens, file type or drive.",
      "Click a row's name to open its items. Export to CSV… saves every table to one file.",
      "Location shows photos by country, city and place name. The arrow beside a country shows its cities, then their places and spots; a name opens its photos.",
    ],
  },
];

export interface Shortcut {
  keys: string;
  what: string;
}

/** Ctrl on Windows; ⌘ on a Mac. */
export const SHORTCUTS: Shortcut[] = [
  { keys: "Ctrl+1 / Ctrl+2 / Ctrl+3", what: "Calendar, grid, details" },
  { keys: "Ctrl+F", what: "Search" },
  { keys: "Ctrl+A", what: "Select all" },
  { keys: "Ctrl+I", what: "Show or hide the inspector" },
  { keys: "Ctrl+T", what: "Fix the time of the selection" },
  { keys: "Ctrl+O", what: "Open in the default program" },
  { keys: "Ctrl+,", what: "Settings" },
  { keys: "F6", what: "Move between the sidebar, the main area and the inspector" },
  { keys: "Arrows, Page Up/Down, Home, End", what: "Move; with Shift, extend the selection" },
  { keys: "Enter / Backspace", what: "Open / go up a level" },
  { keys: "Esc", what: "Clear the selection, or close the viewer" },
  { keys: "0–5", what: "Stars (0 clears)" },
  { keys: "6 / 7 / 8 / 9", what: "Red, Yellow, Green, Blue label" },
  { keys: "+ / −", what: "Bigger or smaller thumbnails; zoom in the viewer" },
  { keys: "Shift+F10 or the Menu key", what: "The right-click menu" },
];

/** The topics whose title or steps contain every word of `find` (any case). */
export function findTopics(topics: HelpTopic[], find: string): HelpTopic[] {
  const words = find.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return topics;
  return topics.filter((t) => {
    const text = `${t.title} ${t.steps.join(" ")}`.toLowerCase();
    return words.every((w) => text.includes(w));
  });
}
