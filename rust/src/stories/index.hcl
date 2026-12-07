screen "stories" {
    seed = "#4F5B93"
    # Plain grey surfaces, with the seed kept as the one accent colour.
    style = "rainbow"

    # The rows this device keeps in its own tables, stories.storyboard and stories.asset, as blob/storyboard.rs and
    # blob/asset.rs lay them out. Only the fields the page reads are named. The page reads and writes these tables and
    # nothing else: it opens, changes and plays with no connection. A storyboard is one row of 508144 bytes. Its
    # first 64 bytes are its id and its counts; its lists sit at their own places in the row: scenes at 80, shots at
    # 251856, reel slots at 280528, audio tracks at 301008, cuts at 500048. The counts sit again at the row's end:
    # scenes at 508116, shots at 508120, cuts at 508124, reel at 508128.
    record "storyboard" {
        size = 64
        id = uuid(0)
        scenes = number(16, 4)
        shots = number(20, 4)
        cuts = number(24, 4)
        reel = number(28, 4)
        tracks = number(32, 4)
    }
    # What the page keeps about a chat beside its messages: its name ("" until it has one), what its user said first, and
    # when it was last answered, in ms. One row, in a table of its own: stories.chat_head.<chat id>.
    record "chat_head" {
        size = 512
        title = text(0, 120)
        first = text(120, 384)
        updated = number(504, 8)
    }
    # An id on its own, as a storyboard's row holds its id a second time after its first 64 bytes.
    record "node" {
        size = 16
        id = uuid(0)
    }
    # A change this device has made, in the order made: what to send to the server and where. A POST with a table
    # points at a row of this device's table, table and row number from 0, as a write-ahead log points at data
    # rather than copying it: its bytes are read when it is sent. A PUT is one piece, 1 MiB, of a media file on this
    # device. Nothing sends these yet: when a change goes to the server is not decided.
    record "queued" {
        size = 1280
        method = text(0, 8)
        url = text(8, 1000)
        table = text(1008, 64)
        row = number(1072, 8)
        row_size = number(1080, 8)
        piece = number(1088, 8)
        total = number(1096, 8)
        file = text(1104, 128)
        done = number(1232, 1)
    }
    record "scene" {
        size = 15736
        place = number(15560, 1)
        air = number(15561, 1)
        light = number(15562, 1)
        id = uuid(15720)
    }
    record "shot" {
        size = 224
        id = uuid(38)
        scene_id = uuid(54)
        scale = number(86, 1)
        angle = number(87, 1)
        composition = number(88, 1)
        rig = number(89, 1)
        note = text(96, 128)
    }
    record "slot" {
        size = 40
        start_ms = number(0, 8)
        duration_ms = number(8, 8)
        shot_id = uuid(24)
    }
    record "track" {
        size = 24880
        asset_id = uuid(24624)
    }
    record "cut" {
        size = 40
        from = uuid(4)
        to = uuid(20)
        operator = number(36, 1)
    }
    record "asset" {
        size = 128
        id = uuid(64)
        name = text(80, 48)
    }

    # What this device's tables hold. Every storyboard's counts, for the list: [{ scenes, shots, reel }]. Then, of the
    # storyboard the studio works on: its first 64 bytes, its id, and the rows of each kind.
    state "storyboard_rows" {
        value = []
    }
    state "head_rows" {
        value = []
    }
    state "storyboard_id" {
        value = ""
    }
    state "new_id" {
        value = ""
    }
    state "scene_rows" {
        value = []
    }
    state "shot_rows" {
        value = []
    }
    state "slot_rows" {
        value = []
    }
    state "track_rows" {
        value = []
    }
    state "cut_rows" {
        value = []
    }
    state "asset_rows" {
        value = []
    }
    # The storyboard the studio works on: its row in the table, from 1, and 0 while there is none.
    state "storyboard_row" {
        value = 0
    }
    # That storyboard's scenes in order: [{ place, air, light, color, shots }]. place, air and light are picked from
    # their lists, "" when not picked; shots are the places of its shots in `shots`. The colour marks a scene.
    state "scenes" {
        value = []
    }
    state "scene_colors" {
        value = ["#38BDF8", "#FBBF24", "#C084FC", "#34D399", "#FB7185", "#A3E635"]
    }
    # Its shots in order: [{ id, scene, scale, angle, composition, rig, note, cut, slot, next, file, still }]. Every
    # value but the note is picked from a list, "" when not picked. scene is its scene's place in `scenes`. slot is the
    # place in `slots` of the reel slot that holds it, -1 while it is not on the reel; next is the shot placed after
    # it there, -1 when it is the last; cut is how it joins that shot. file is the shot's video and still its picture:
    # the names of the assets that carry the shot's id, "" while there is none. The name ending in .mp4 is the video.
    state "shots" {
        value = []
    }
    # Its reel in order: [{ shot, start_ms, duration_ms, end_ms }]. A slot puts one shot on the master clock: where
    # it starts and how long it runs. shot is that shot's place in `shots`.
    state "slots" {
        value = []
    }
    # How long a new slot runs until its edge is dragged: one second, as a new panel is in Storyboard Pro. It is the
    # shortest a slot can be dragged to as well.
    state "new_slot_ms" {
        value = 1000
    }
    # The storyboard's sound: its file, "" while it has none, and how long it runs.
    state "sound_file" {
        value = ""
    }
    # Whether the storyboard's sound and videos are on this device: the reel's videos are placed only once they are.
    state "media_ready" {
        value = false
    }
    # The shots' stills on this device: each still's name to the address this device draws its file from. And the
    # names of the shots' videos that are on this device.
    state "pictures" {
        value = {}
    }
    state "kept_videos" {
        value = []
    }
    state "kept_url" {
        value = ""
    }
    state "duration_ms" {
        value = 0
    }
    state "scene_fields" {
        value = ["place", "air", "light"]
    }
    state "scene_field_names" {
        value = { place = "Place", air = "Air", light = "Light" }
    }
    # The server's name for each scene field, and where each field of a scene and of a shot sits in its record.
    state "scene_field_paths" {
        value = { place = "archetype", air = "atmosphere", light = "lighting" }
    }
    state "scene_field_places" {
        value = { place = 15560, air = 15561, light = 15562 }
    }
    state "shot_field_places" {
        value = { scale = 86, angle = 87, composition = 88, rig = 89 }
    }
    state "shot_field_names" {
        value = { scale = "Scale", angle = "Angle", composition = "Composition", rig = "Rig", cut = "Cut" }
    }
    # The lists a scene's and a shot's values are picked from, as the storyboard numbers them: a value is kept as its
    # place in its list, from 1, and 0 when not picked.
    state "options" {
        value = {
            place = ["Domestic bedroom", "Concrete warehouse", "Subway platform", "Neon alleyway", "Brutalist hall", "Open desert", "Abstract void"],
            air = ["Clear", "Dust motes", "Heavy fog", "Smoke haze", "Rain slicked", "Ash fall"],
            light = ["Single window side", "Harsh overhead", "Neon backlit", "Chiaroscuro low key", "Overcast flat", "Pitch dark silhouette", "Strobe pulse"],
            scale = ["Extreme close up", "Close up", "Medium close up", "Medium shot", "Wide shot", "Extreme wide"],
            angle = ["Eye level", "Low angle", "High angle", "Overhead birds eye", "Dutch roll"],
            composition = ["Rule of thirds", "Center symmetry", "Golden ratio", "Negative space left", "Negative space right", "Leading lines"],
            rig = ["Static tripod", "Dolly track", "Steadicam follow", "Crane arc", "Handheld jitter", "Whip pan"],
            cut = ["Match on action", "Eyeline match", "J cut", "L cut", "Metric beat cut", "Rhythmic velocity cut", "Tonal contrast cut", "Intellectual metaphor cut"]
        }
    }
    state "fields" {
        value = ["scale", "angle", "composition", "rig"]
    }
    # The timeline's scale: how many dp one second is wide.
    state "px_per_second" {
        value = 150
    }
    state "loaded" {
        value = false
    }
    # The sound's loudness, 50 levels a second, as the timeline's waveform.
    state "track_peaks" {
        value = null
    }
    state "kept_size" {
        value = 0
    }
    state "handle" {
        value = 0
    }
    # The reel slot under the playhead, -1 when there is none there.
    state "current_slot" {
        value = -1
    }
    # How long the timeline is: the sound, or the reel when it runs past it.
    state "timeline_ms" {
        value = 0
    }
    # What the steps keep while they read and while a slot's length changes.
    state "found" {
        value = -1
    }
    state "moved_ms" {
        value = 0
    }
    # On a phone, the panel under the picture: "ai" or "shots".
    state "panel" {
        value = "shots"
    }
    # The storyboards dialog: whether it is open.
    state "storyboards_open" {
        value = false
    }
    # The value being picked, as "<shot>.<field>" or "scene<scene>.<field>"; empty when no list is open.
    state "menu_open" {
        value = ""
    }
    # The timeline's width on screen, and the place a scrub asks for.
    state "timeline_width" {
        value = 0
    }
    state "scrub_ms" {
        value = 0
    }
    # The AI. The page says everything about it; the reader only runs Koog as the page asks. ai_model is the model
    # and where it is reached: Anthropic's own address, and no key. The key is the device's: the setting claude.api,
    # which "/set claude.api <key>" in the chat box keeps. A device that keeps the setting stories.ai.url is sent there.
    state "ai_model" {
        value = { provider = "anthropic", url = "https://api.anthropic.com", key = "", model = "claude-opus-5-5", context_length = 1000000, max_output_tokens = 128000 }
    }
    # The file this page is, among the files this device keeps: the model changes the page by changing this file.
    state "ai_own_file" {
        value = "stories.hcl"
    }
    # What the model is told first. It never changes with the storyboard, so the provider keeps it (prompt caching).
    state "ai_system" {
        value = "You operate an app for its user. The app is a reader that runs pages written in HCL. You see and change the open page with these tools.\nlook: what the open page holds right now: its state values (a long one by its start and its length), its records with their layout, the names of its steps blocks, and what is on screen, each control with the line its events start at. look with detail \"state NAME\" gives one state in full, \"steps NAME\" one named steps block, and \"line N\" the block that starts at that line: read what a control does there before you do the same.\nrun: HCL the reader runs on the open page. Top-level step blocks (set, call, if, for, run and the like) run in order with the page's own state, steps and functions. A state \"NAME\" { value = ... } block makes a state the page does not have yet. It takes no parts: what the page shows is changed in the page's file. The answer is ok with the states that changed, or the error to mend.\ngrammar: with a name, what that step, part, function, call or block is for, what it takes and what its events give, and then how the open page uses it, as HCL. grammar \"part\" is what every part takes. Ask it before you use a name you have not used: do not guess what a block takes. Every name this reader knows is listed at the end of this: its steps, calls, functions, parts, slots, icons, text styles, font weights, colors and shapes. Pick from those: a name that is not there cannot be drawn.\nsee: a picture of the open page as this screen draws it now. look tells what the page holds; only see tells how it looks on this screen, which may be a phone or a wide window. After you change what the page shows, see it, and mend what is cut off, squeezed, hidden or out of place before you answer.\npress, type and drag: a hand on the page's controls. look gives each control with the line each of its events starts at. press, type and drag take that line and run the event as a finger, the keyboard or a drag runs it, with the control's own values, and answer with the states that changed, the page's error among them. A control drawn for the items of a list also needs rows: which item, counted from 1, and for a list inside a list one number for each, the outer list first. What a finger could not do is refused, with the reason: a control that is greyed out, inside something closed, or not drawn now. For a page you opened over this one, give its name as screen, to look as well. After you make or change a control, try it with them before you answer: a control that looks right can still do nothing, or the wrong thing, when it is pressed, typed in or dragged. They do not tell whether something drawn over a control hides it: see shows that.\nFiles. The open page is the file ${ai_own_file} among the files this device keeps: what the page shows and does is that text. run does something now (a step, a change to the data). To change the page itself (a new control, a changed layout, a new or changed steps block), change its file: find gives the lines of a file that hold a text, read gives lines of a file, edit puts a new text in place of one exact piece of the file, and write keeps a whole file. The old text of an edit must be in the file exactly once, with its spaces and line ends, so give enough of it. A .hcl text that is not a page this reader can open is not written, and you get why with the line. After a good edit or write of a page's file, that page shows the change at once wherever it is open, and keeps its values.\nCommands. In the chat box a line that starts with / is a command. The page runs it itself: nothing of that line reaches you, and you cannot run a command. There is one: /set key value keeps the text setting key on this device, where kept(key) reads it. The key this chat uses for the model is the setting claude.api. When the user asks which commands there are, name it and how it is typed.\nThe data. The storyboard is one row of 508144 bytes in the table stories.storyboard on this device. Row n starts at (n - 1) * 508144 and the open one is storyboard_row. Inside the row: its head (record storyboard) at 0; the scenes (record scene, 15736 bytes each) from 80; the shots (record shot, 224 each) from 251856; the reel's slots (record slot, 40 each) from 280528; the sound tracks (record track, 24880 each) from 301008; the cuts (record cut, 40 each) from 500048; and the counts once more as 4-byte numbers at 508116 scenes, 508120 shots, 508124 cuts, 508128 reel. A picked value (place, air, light, scale, angle, composition, rig, a cut's operator) is kept as its place in the page's options list counted from 1, and 0 is none.\nEach record's fields, as name, kind, the byte it starts at from the record's own start, and its length in bytes; a uuid is 16 bytes. storyboard: id uuid 0; scenes number 16 (4); shots number 20 (4); cuts number 24 (4); reel number 28 (4); tracks number 32 (4). scene: place number 15560 (1); air number 15561 (1); light number 15562 (1); id uuid 15720. shot: id uuid 38; scene_id uuid 54, the scene it belongs to; scale number 86 (1); angle number 87 (1); composition number 88 (1); rig number 89 (1); note text 96 (128). slot: start_ms number 0 (8); duration_ms number 8 (8); shot_id uuid 24, the shot it shows. track: asset_id uuid 24624. cut: from uuid 4 and to uuid 20, the two shots' ids; operator number 36 (1).\nThis device's table is the storyboard: there is no other copy to save to. A change is one table.write into the row and one row added to stories.queue, as the page's own controls do, and then the page's steps that read the row again. What no control does (moving or removing a shot, say) you may still do by writing the row; say so plainly when no queue row fits it.\nLook before you act. Use what the page already has: the steps its own controls run. When you are done, tell the user what you did in one or two plain sentences.\nWhen what is asked needs a storyboard and none is open, make one with the steps the New storyboard button runs, and go on: do not ask first."
    }
    # The reader's own list of names (reader.grammar): it goes to the model after ai_system with every request, as a
    # tool list does. It is the same text each time, so the provider keeps that too.
    state "ai_names" {
        value = ""
    }
    # The model's tools. Each runs one of this page's steps blocks: the model's arguments are in ai_args, and
    # ai_result is the answer it gets.
    state "ai_tools" {
        value = [
            { name = "look", description = "What the open page holds right now. No detail: every state, the records with their layout, the steps blocks' names and what is on screen, each control with the line its events start at.", parameters = [{ name = "detail", description = "\"state NAME\" for one state in full, \"steps NAME\" for one steps block as HCL, \"line N\" for the block that starts at that line as HCL, or nothing" }, { name = "screen", description = "the name of another page that is open now, to look at that one: an app you loaded, as hello for hello.hcl. Nothing for this page" }], steps = "ai_tool_look", args_into = "ai_args", result = "ai_result" },
            { name = "run", description = "Runs HCL on the open page: step blocks run in order, a state block makes a new state. It takes no parts. Answers ok with the states that changed, or the error.", parameters = [{ name = "hcl", description = "the HCL text" }], steps = "ai_tool_run", args_into = "ai_args", result = "ai_result" },
            { name = "grammar", description = "What one step, part, function, call or block is for, what it takes and what its events give; then how the open page uses it, as HCL. The names themselves are listed in what you were told first.", parameters = [{ name = "name", description = "a step, part, function or call" }], steps = "ai_tool_grammar", args_into = "ai_args", result = "ai_result" },
            { name = "find", description = "The lines of a file this device keeps that hold a text: each as its number, a colon and a space, then the line. At most 40 lines are given.", parameters = [{ name = "file", description = "the file's name, as stories.hcl" }, { name = "text", description = "the text to look for, exactly" }], steps = "ai_tool_find", args_into = "ai_args", result = "ai_result" },
            { name = "read", description = "Lines of a file this device keeps: each as its number, a colon and a space, then the line. 200 lines from the first when no more is said, at most 400 at once.", parameters = [{ name = "file", description = "the file's name" }, { name = "from", description = "the number of the first line wanted, or nothing for 1" }, { name = "count", description = "how many lines, or nothing for 200" }], steps = "ai_tool_read", args_into = "ai_args", result = "ai_result" },
            { name = "edit", description = "Puts a new text in place of one exact piece of a file this device keeps. The old text must be in the file exactly once. A .hcl file that would no longer be a page is not written. Answers ok, or the error.", parameters = [{ name = "file", description = "the file's name" }, { name = "old", description = "the text to take out, exactly as it is in the file, without line numbers" }, { name = "new", description = "the text to put in its place" }], steps = "ai_tool_edit", args_into = "ai_args", result = "ai_result" },
            { name = "write", description = "Keeps a whole file on this device, in place of the one of that name when there is one. A .hcl text that is not a page is not written. Answers ok, or the error.", parameters = [{ name = "file", description = "the file's name" }, { name = "text", description = "the whole text of the file" }], steps = "ai_tool_write", args_into = "ai_args", result = "ai_result" },
            { name = "see", description = "A picture of the open page as this screen draws it now. Use it after you change what the page shows: what is cut off, squeezed or hidden shows only in the picture. A dialog, menu or sheet that is open over the page is in it.", parameters = [], steps = "ai_tool_see", args_into = "ai_args", result = "ai_picture" },
            { name = "press", description = "Presses a control as a finger does: runs the event that starts at the line look gives beside the control (on_click, on_long_press, on_tap, on_dismiss and the like). Refused, with the reason, when a finger could not press it. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the event starts at, as look gives it" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "x", description = "only for an on_tap that reads where it was tapped: the place inside the control, in dp from its left edge" }, { name = "y", description = "that place, in dp from the control's top edge" }, { name = "value", description = "only for an event the control itself hands a value, as a slider's on_change gets the slider's number: that value" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_press", args_into = "ai_args", result = "ai_result" },
            { name = "drag", description = "Drags a control as a finger does: runs its on_drag_start when it has one, then its on_drag with the whole move, then its on_drag_end when it has one. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the control's on_drag starts at, as look gives it" }, { name = "delta_x", description = "how far the finger moves to the right, in dp; a minus number is to the left; nothing for 0" }, { name = "delta_y", description = "how far the finger moves down, in dp; a minus number is up; nothing for 0" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_drag", args_into = "ai_args", result = "ai_result" },
            { name = "type", description = "Types into a text field as the keyboard does: runs the field's on_change with the text, as a text. For a slider, or another control that hands its event a number, use press with value. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the field's on_change starts at, as look gives it" }, { name = "text", description = "the whole text the field holds after the typing" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_type", args_into = "ai_args", result = "ai_result" }
        ]
    }
    state "ai_args" {
        value = {}
    }
    state "ai_result" {
        value = ""
    }
    # What the file tools hold while one of them works, emptied when it is done: the file's name, its size, its bytes,
    # its lines, its text, how many times a text was found, the lines a read gives, and what the check said.
    state "ai_file_name" {
        value = ""
    }
    state "ai_file_size" {
        value = 0
    }
    state "ai_file_bytes" {
        value = ""
    }
    state "ai_file_lines" {
        value = []
    }
    state "ai_file_text" {
        value = ""
    }
    state "ai_file_found" {
        value = 0
    }
    state "ai_file_from" {
        value = 0
    }
    state "ai_file_to" {
        value = 0
    }
    state "ai_file_check" {
        value = ""
    }
    # The picture of the page the see tool last took, as the bytes of a PNG.
    state "ai_picture" {
        value = ""
    }
    # What the start and the end of a drag answered, while the drag tool works.
    state "ai_fired" {
        value = ""
    }
    # A chat with the AI. A chat exists once its first message is sent: until then the panel is empty and nothing is kept.
    # Koog keeps each chat's messages in its own table on this device, named stories.messages.<chat id>, and the page
    # keeps its head beside it (record chat_head), so the chats are the chat_head tables. A chat belongs to the page, not
    # to a storyboard: it stays open whichever storyboard is open, and with none. ai_session is the open chat's id, ""
    # while the panel is empty; ai_title its name and ai_first what its user said first. ai_last_open is the chat that
    # was last open, kept on this device, "" for the empty panel.
    state "ai_session" {
        value = ""
    }
    state "ai_title" {
        value = ""
    }
    state "ai_first" {
        value = ""
    }
    # A request's steps are kept as they happen, so one that was stopped, that failed or that the app closed under is in
    # the chat as far as it got. ai_unfinished is what the model is told about it when the next request starts: Koog
    # gives it as the result of each tool call that got none, and as words of the user's after them.
    state "ai_unfinished" {
        value = "[The request above did not finish: it was stopped, or it failed.]"
    }
    state "ai_last_open" {
        value = ""
        local = true
        key = "stories.ai.last_open"
    }
    state "chat_heads" {
        value = []
    }
    # A chat's name is written by the model, in a request of its own beside the first answer, as chat apps name a
    # chat (LibreChat: its own title request, on its own model, started with the response). ai_title_model is the
    # small model that writes it and ai_title_system what it is told; ai_title_new is the name it wrote for the chat
    # sent under ai_title_for.
    state "ai_title_model" {
        value = { model = "claude-haiku-5-5", context_length = 200000, max_output_tokens = 64000 }
    }
    state "ai_title_system" {
        value = "Name a chat from the user's first message in it: what the user asks for, in at most six words. A message of a few words is its own name: for the message Play, answer Play. Never describe the message, never judge it, never answer it. Answer with the name only: no quotes, no full stop."
    }
    state "ai_title_new" {
        value = ""
    }
    state "ai_title_for" {
        value = ""
    }
    state "ai_title_got" {
        value = ""
    }
    state "ai_title_error" {
        value = ""
    }
    # The chats, newest first: [{ id, title, updated, first }]. The history dialog, the chat whose
    # menu is open, the chat being renamed with the name typed, and the chat asked to be deleted.
    state "ai_chats" {
        value = []
    }
    state "chat_names" {
        value = []
    }
    state "ai_history_open" {
        value = false
    }
    state "ai_chat_menu" {
        value = ""
    }
    state "ai_rename" {
        value = ""
    }
    state "ai_rename_text" {
        value = ""
    }
    state "ai_delete" {
        value = ""
    }
    # The name of the chat being deleted, said in the question.
    state "ai_delete_name" {
        value = ""
    }
    # A checkpoint is what one of the user's messages is undone to, in files on this device named after the chat and
    # the message's number. Its head is stories.checkpoint.<chat id>.<message number>, a text: the
    # first line is the size the chat's table had before the message, and each line after it is one file the AI
    # changed while it answered, as the file's size before the change (-1 when there was no such file), a tab and the
    # file's name. That file as it was is kept under the head's name, a dot and the line's number. The names never
    # start as a chat's table does: on the web, tables and files sit in one folder, and the chat list reads every name
    # that starts as a chat's. ai_point_file is the head the request under way has, ai_point_made whether that request
    # made it, and ai_failed_point whether a request that failed left one. ai_point_head, ai_point_lines,
    # ai_point_bytes and ai_point_known are a head being read: its name, its lines, bytes on their way to or from a
    # file, and whether a file is in it already. ai_undo is the number of the message Undo was asked for, 0 for none,
    # and ai_undo_text what that message said.
    state "ai_point_file" {
        value = ""
    }
    state "ai_point_made" {
        value = false
    }
    state "ai_point_size" {
        value = 0
    }
    state "ai_failed_point" {
        value = false
    }
    state "ai_point_head" {
        value = ""
    }
    state "ai_point_lines" {
        value = []
    }
    state "ai_point_bytes" {
        value = ""
    }
    state "ai_point_known" {
        value = false
    }
    # The storyboard's row as it was before the message is kept under the head's name and ".row", when a storyboard is
    # open. ai_row and ai_row_before are that row on its way to or from the file.
    state "ai_row" {
        value = ""
    }
    # While Undo puts rows back: the size of the storyboards' table, the id of the row being looked at, and the places
    # (from 0) of the storyboards that got a row back, each to be queued once.
    state "ai_row_table" {
        value = 0
    }
    state "ai_row_id" {
        value = ""
    }
    state "ai_row_places" {
        value = []
    }
    state "ai_row_before" {
        value = ""
    }
    state "ai_users" {
        value = 0
    }
    state "ai_asked" {
        value = ""
    }
    state "ai_ended" {
        value = true
    }
    state "ai_undo" {
        value = 0
    }
    state "ai_undo_text" {
        value = ""
    }
    state "ai_gone" {
        value = []
    }
    state "ai_gone_users" {
        value = 0
    }
    # ai_pinned is whether the reader is at the end of the talk, so the talk follows its newest line; ai_loaded is the
    # chat the talk was last laid out for; ai_copied is the answer whose words were just copied, -1 for none.
    state "ai_pinned" {
        value = true
    }
    state "ai_loaded" {
        value = ""
    }
    state "ai_copied" {
        value = -1
    }
    # ai_turns is the open chat's messages, Koog's own, read with role(), parts(), text(), tool(), args(), output() and is_error(); ai_items is the same drawn: [{ kind = "you" | "ai", text }] and, for the things the AI did between,
    # [{ kind = "steps", steps, count, failed }]. ai_open is the steps item whose list is open, -1 for none.
    state "ai_turns" {
        value = []
    }
    state "ai_items" {
        value = []
    }
    state "ai_open" {
        value = -1
    }
    # What is being typed, what was sent, whether the AI is at work, what it has done so far in this request (Koog's
    # events), its answer, and why the last request failed, "" when it did not.
    state "ai_text" {
        value = ""
    }
    state "ai_sent" {
        value = ""
    }
    state "ai_busy" {
        value = false
    }
    # While the AI works: ai_done is each step it has finished, by name, and ai_running the tool running now ("" while
    # the model decides). A step is named by its tool: ai_step_names when done, ai_step_running while it runs.
    state "ai_done" {
        value = []
    }
    state "ai_running" {
        value = ""
    }
    state "ai_step_names" {
        value = { look = "Looked at the page", grammar = "Checked what the app can do", run = "Worked on the storyboard", find = "Searched a file", read = "Read a file", edit = "Changed a file", write = "Wrote a file", see = "Looked at the screen", press = "Pressed a control", drag = "Dragged a control", type = "Typed in a field" }
    }
    state "ai_step_running" {
        value = { look = "Looking at the page…", grammar = "Checking what the app can do…", run = "Working on the storyboard…", find = "Searching a file…", read = "Reading a file…", edit = "Changing a file…", write = "Writing a file…", see = "Looking at the screen…", press = "Pressing a control…", drag = "Dragging a control…", type = "Typing in a field…" }
    }
    state "ai_answer" {
        value = ""
    }
    # The answer being written: ai_chunks is the flow its pieces are emitted into as the model streams them, a new one
    # for each request and "" before the first; ai_streaming is whether a piece of this request's answer has come.
    state "ai_chunks" {
        value = ""
    }
    state "ai_streaming" {
        value = false
    }
    state "ai_error" {
        value = ""
    }
    # What a command typed in the chat box answered ("/set key value" and the like): one line shown above the box,
    # until the next command or message. "" for none.
    state "ai_note" {
        value = ""
    }

    # A scrub to scrub_ms: the count is set there, the sound paused.
    steps "scrub" {
        call {
            name = "video_engine.on_scrub_frame"
            dragged_frame = floor(max(0, min(timeline_ms - 1, scrub_ms)) * sample_rate() / 1000)
        }
    }

    # The storyboards this device keeps are counted. With none picked yet, the studio takes the newest.
    steps "fetch" {
        call {
            name = "table.size"
            table = "stories.storyboard"
            into = "kept_size"
        }
        set {
            name = "storyboard_rows"
            value = []
        }
        for {
            over = range(0, floor(kept_size / 508144))
            as = "sb"
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = sb * 508144
                count = 64
                as = "storyboard"
                into = "head_rows"
            }
            set {
                name = "storyboard_rows"
                value = append(storyboard_rows, { scenes = head_rows[0].scenes, shots = head_rows[0].shots, reel = head_rows[0].reel })
            }
        }
        if {
            when = storyboard_row == 0 || storyboard_row > size(storyboard_rows)
            set {
                name = "storyboard_row"
                value = size(storyboard_rows)
            }
        }
    }

    # The storyboard the studio works on is read from this device's table into scenes, shots and slots.
    steps "read_board" {
        set {
            name = "scenes"
            value = []
        }
        set {
            name = "shots"
            value = []
        }
        set {
            name = "slots"
            value = []
        }
        set {
            name = "sound_file"
            value = ""
        }
        if {
            when = storyboard_row > 0
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144
                count = 64
                as = "storyboard"
                into = "head_rows"
            }
            set {
                name = "storyboard_id"
                value = head_rows[0].id
            }
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 80
                count = head_rows[0].scenes * 15736
                as = "scene"
                into = "scene_rows"
            }
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 251856
                count = head_rows[0].shots * 224
                as = "shot"
                into = "shot_rows"
            }
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 280528
                count = head_rows[0].reel * 40
                as = "slot"
                into = "slot_rows"
            }
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 301008
                count = head_rows[0].tracks * 24880
                as = "track"
                into = "track_rows"
            }
            call {
                name = "table.read"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 500048
                count = head_rows[0].cuts * 40
                as = "cut"
                into = "cut_rows"
            }
            call {
                name = "table.read"
                table = "stories.asset"
                as = "asset"
                into = "asset_rows"
            }
            for {
                over = range(0, size(scene_rows))
                as = "sc"
                set {
                    name = "scenes"
                    value = append(scenes, {
                        place = scene_rows[sc].place == 0 ? "" : options.place[scene_rows[sc].place - 1],
                        air = scene_rows[sc].air == 0 ? "" : options.air[scene_rows[sc].air - 1],
                        light = scene_rows[sc].light == 0 ? "" : options.light[scene_rows[sc].light - 1],
                        color = scene_colors[sc % size(scene_colors)],
                        shots = []
                    })
                }
            }
            for {
                over = range(0, size(shot_rows))
                as = "sh"
                set {
                    name = "found"
                    value = -1
                }
                for {
                    over = range(0, size(scene_rows))
                    as = "sc"
                    if {
                        when = scene_rows[sc].id == shot_rows[sh].scene_id
                        set {
                            name = "found"
                            value = sc
                        }
                    }
                }
                set {
                    name = "shots"
                    value = append(shots, {
                        id = shot_rows[sh].id,
                        scene = found,
                        scale = shot_rows[sh].scale == 0 ? "" : options.scale[shot_rows[sh].scale - 1],
                        angle = shot_rows[sh].angle == 0 ? "" : options.angle[shot_rows[sh].angle - 1],
                        composition = shot_rows[sh].composition == 0 ? "" : options.composition[shot_rows[sh].composition - 1],
                        rig = shot_rows[sh].rig == 0 ? "" : options.rig[shot_rows[sh].rig - 1],
                        note = shot_rows[sh].note,
                        cut = "",
                        slot = -1,
                        next = -1,
                        file = "",
                        still = ""
                    })
                }
                # The shot's video and its still, by the assets that carry the shot's id.
                for {
                    over = range(0, size(asset_rows))
                    as = "as"
                    if {
                        when = asset_rows[as].id == shot_rows[sh].id
                        set {
                            name = "shots"
                            value = set_at(shots, sh, put(shots[sh], ends_with(asset_rows[as].name, ".mp4") ? "file" : "still", asset_rows[as].name))
                        }
                    }
                }
                if {
                    when = found >= 0
                    set {
                        name = "scenes"
                        value = set_at(scenes, found, put(scenes[found], "shots", append(scenes[found].shots, sh)))
                    }
                }
            }
            for {
                over = range(0, size(slot_rows))
                as = "sl"
                set {
                    name = "found"
                    value = -1
                }
                for {
                    over = range(0, size(shot_rows))
                    as = "sh"
                    if {
                        when = shot_rows[sh].id == slot_rows[sl].shot_id
                        set {
                            name = "found"
                            value = sh
                        }
                    }
                }
                set {
                    name = "slots"
                    value = append(slots, {
                        shot = found,
                        start_ms = slot_rows[sl].start_ms,
                        duration_ms = slot_rows[sl].duration_ms,
                        end_ms = slot_rows[sl].start_ms + slot_rows[sl].duration_ms
                    })
                }
                if {
                    when = found >= 0 && shots[found].slot == -1
                    set {
                        name = "shots"
                        value = set_at(shots, found, put(shots[found], "slot", sl))
                    }
                }
            }
            # The shot placed after each shot on the reel, and how the two join.
            for {
                over = range(0, size(slots))
                as = "sl"
                if {
                    when = sl + 1 < size(slots) && slots[sl].shot >= 0 && shots[slots[sl].shot].slot == sl
                    set {
                        name = "shots"
                        value = set_at(shots, slots[sl].shot, put(shots[slots[sl].shot], "next", slots[sl + 1].shot))
                    }
                }
            }
            for {
                over = range(0, size(shots))
                as = "sh"
                if {
                    when = shots[sh].next >= 0
                    for {
                        over = range(0, size(cut_rows))
                        as = "ct"
                        if {
                            when = cut_rows[ct].from == shots[sh].id && cut_rows[ct].to == shots[shots[sh].next].id && cut_rows[ct].operator > 0
                            set {
                                name = "shots"
                                value = set_at(shots, sh, put(shots[sh], "cut", options.cut[cut_rows[ct].operator - 1]))
                            }
                        }
                    }
                }
            }
            # The first audio track's sound, by the asset its id names.
            if {
                when = size(track_rows) > 0
                for {
                    over = range(0, size(asset_rows))
                    as = "as"
                    if {
                        when = asset_rows[as].id == track_rows[0].asset_id
                        set {
                            name = "sound_file"
                            value = asset_rows[as].name
                        }
                    }
                }
            }
        }
        run {
            steps = "measure"
        }
    }

    # How long the timeline is: the sound, or the reel when it runs past it.
    steps "measure" {
        set {
            name = "timeline_ms"
            value = duration_ms
        }
        for {
            over = slots
            as = "slot"
            if {
                when = slot.end_ms > timeline_ms
                set {
                    name = "timeline_ms"
                    value = slot.end_ms
                }
            }
        }
    }

    # The storyboard's media is on this device, each file under the name its asset row gives it. The sound is put on
    # the timeline, each still's address is kept for its card, and the videos that are here are noted for the reel.
    steps "load_media" {
        set {
            name = "media_ready"
            value = false
        }
        for {
            over = timeline_audio_handles()
            as = "old"
            call {
                name = "timeline.remove_clip"
                handle = old
            }
        }
        set {
            name = "track_peaks"
            value = null
        }
        set {
            name = "duration_ms"
            value = 0
        }
        set {
            name = "kept_videos"
            value = []
        }
        if {
            when = sound_file != ""
            call {
                name = "file.size"
                file = sound_file
                into = "kept_size"
            }
            if {
                when = kept_size > 0
                call {
                    name = "timeline.add_audio_clip"
                    file = sound_file
                    start_ms = 0
                    peaks_into = "track_peaks"
                    peaks_per_second = 50
                    duration_ms_into = "duration_ms"
                    into = "handle"
                }
            }
        }
        for {
            over = shots
            as = "shot"
            if {
                when = shot.file != ""
                call {
                    name = "file.size"
                    file = shot.file
                    into = "kept_size"
                }
                if {
                    when = kept_size > 0
                    set {
                        name = "kept_videos"
                        value = append(kept_videos, shot.file)
                    }
                }
            }
            if {
                when = shot.still != ""
                call {
                    name = "file.size"
                    file = shot.still
                    into = "kept_size"
                }
                if {
                    when = kept_size > 0
                    call {
                        name = "file.url"
                        file = shot.still
                        into = "kept_url"
                    }
                    set {
                        name = "pictures"
                        value = put(pictures, shot.still, kept_url)
                    }
                }
            }
        }
        run {
            steps = "measure"
        }
        set {
            name = "media_ready"
            value = true
        }
    }

    # The engine's video clips are made the reel again: one clip for each slot whose shot's video is on this device, at
    # the slot's place and of its length. While nothing plays, the picture under the playhead is shown again.
    steps "place_videos" {
        for {
            over = timeline_video_handles()
            as = "old"
            call {
                name = "timeline.remove_clip"
                handle = old
            }
        }
        for {
            over = slots
            as = "slot"
            if {
                when = slot.shot >= 0 && index_of(kept_videos, shots[slot.shot].file) >= 0
                call {
                    name = "timeline.add_video_clip"
                    asset_id = shots[slot.shot].file
                    start_ms = slot.start_ms
                    duration_ms = slot.duration_ms
                    into = "handle"
                }
            }
        }
        if {
            when = !audio_engine_is_playing()
            set {
                name = "scrub_ms"
                value = audio_engine_current_ms()
            }
            run {
                steps = "scrub"
            }
        }
    }

    # The studio turns to storyboard_row: its scenes, shots and reel, then its sound and videos, with the playhead at the
    # start, and the talk with the AI about it.
    steps "open_storyboard" {
        run {
            steps = "read_board"
        }
        run {
            steps = "load_media"
        }
        set {
            name = "scrub_ms"
            value = 0
        }
        run {
            steps = "scrub"
        }
    }

    # The model's three tools, each one ability of the reader.
    steps "ai_tool_look" {
        call {
            name = "page.look"
            detail = has(ai_args, "detail") ? get(ai_args, "detail") : ""
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    steps "ai_tool_run" {
        call {
            name = "page.run"
            hcl = has(ai_args, "hcl") ? get(ai_args, "hcl") : ""
            into = "ai_result"
        }
    }
    steps "ai_tool_grammar" {
        call {
            name = "reader.grammar"
            of = has(ai_args, "name") ? get(ai_args, "name") : ""
            into = "ai_result"
        }
    }
    # see: the open page as this screen draws it, handed to the model as a picture.
    steps "ai_tool_see" {
        call {
            name = "page.picture"
            into = "ai_picture"
        }
    }
    # press, type and drag: a hand on the page's controls. Each runs the event that starts at the line the model gives, as
    # look gave it, through page.fire, and answers with what page.fire says: the states that changed, or why not.
    steps "ai_tool_press" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = has(ai_args, "x") ? { tap_x = number(get(ai_args, "x")), tap_y = has(ai_args, "y") ? number(get(ai_args, "y")) : 0 } : has(ai_args, "value") ? { it = number(get(ai_args, "value")) == null ? get(ai_args, "value") : number(get(ai_args, "value")) } : {}
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    # A finger's drag runs the control's on_drag_start, its on_drag with the move, and its on_drag_end: so does this, the
    # start and the end only when the control has them (page.fire answers "" for an event the control has not).
    steps "ai_tool_drag" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            event = "on_drag_start"
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_fired"
        }
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = { delta_x = has(ai_args, "delta_x") ? number(get(ai_args, "delta_x")) : 0, delta_y = has(ai_args, "delta_y") ? number(get(ai_args, "delta_y")) : 0 }
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
        set {
            name = "ai_result"
            value = ai_fired == "" ? ai_result : "${ai_fired}\n${ai_result}"
        }
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            event = "on_drag_end"
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_fired"
        }
        set {
            name = "ai_result"
            value = ai_fired == "" ? ai_result : "${ai_result}\n${ai_fired}"
        }
        set {
            name = "ai_fired"
            value = ""
        }
    }
    steps "ai_tool_type" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = { it = get(ai_args, "text") }
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    # The model's four file tools, each written with the reader's own file calls and text functions.
    # find: the lines of a file that hold a text, each with its number; the first 40, and how many more there are.
    steps "ai_tool_find" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_lines"
                    value = split(ai_file_bytes, "\n")
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
                set {
                    name = "ai_file_found"
                    value = 0
                }
                for {
                    over = range(0, size(ai_file_lines))
                    as = "n"
                    if {
                        when = contains(ai_file_lines[n], get(ai_args, "text"))
                        if {
                            when = ai_file_found < 40
                            set {
                                name = "ai_file_text"
                                value = "${ai_file_text}${n + 1}: ${ai_file_lines[n]}\n"
                            }
                        }
                        set {
                            name = "ai_file_found"
                            value = ai_file_found + 1
                        }
                    }
                }
                set {
                    name = "ai_result"
                    value = ai_file_found == 0 ? "no line of ${ai_file_name} holds that text" : (ai_file_found > 40 ? "${ai_file_text}and ${ai_file_found - 40} more lines hold it" : ai_file_text)
                }
                set {
                    name = "ai_file_lines"
                    value = []
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
            }
        }
    }
    # read: lines of a file, each with its number, from one line on.
    steps "ai_tool_read" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_lines"
                    value = split(ai_file_bytes, "\n")
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_from"
                    value = max(1, has(ai_args, "from") && number(get(ai_args, "from")) != null ? number(get(ai_args, "from")) : 1)
                }
                set {
                    name = "ai_file_to"
                    value = min(size(ai_file_lines), ai_file_from - 1 + min(400, has(ai_args, "count") && number(get(ai_args, "count")) != null ? number(get(ai_args, "count")) : 200))
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
                for {
                    over = range(ai_file_from - 1, ai_file_to)
                    as = "n"
                    set {
                        name = "ai_file_text"
                        value = "${ai_file_text}${n + 1}: ${ai_file_lines[n]}\n"
                    }
                }
                set {
                    name = "ai_result"
                    value = "${ai_file_text}lines ${ai_file_from} to ${ai_file_to} of ${size(ai_file_lines)} in ${ai_file_name}"
                }
                set {
                    name = "ai_file_lines"
                    value = []
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
            }
        }
    }
    # edit: one exact piece of a file gives way to a new text. The old text must be there exactly once.
    steps "ai_tool_edit" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_text"
                    value = bytes_text(ai_file_bytes, 0, ai_file_size)
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_found"
                    value = !has(ai_args, "old") || get(ai_args, "old") == "" ? 0 : size(split(ai_file_text, get(ai_args, "old"))) - 1
                }
                if {
                    when = ai_file_found == 1
                    set {
                        name = "ai_file_text"
                        value = replace(ai_file_text, get(ai_args, "old"), has(ai_args, "new") ? get(ai_args, "new") : "")
                    }
                    run {
                        steps = "ai_file_keep"
                    }
                    else {
                        set {
                            name = "ai_result"
                            value = ai_file_found == 0 ? "error: nothing was written: the old text is not in ${ai_file_name}. It must match exactly, spaces and line ends too, with no line numbers." : "error: nothing was written: the old text is in ${ai_file_name} ${ai_file_found} times. Give more of the text around the one you mean."
                        }
                        set {
                            name = "ai_file_text"
                            value = ""
                        }
                    }
                }
            }
        }
    }
    # write: a whole file is kept.
    steps "ai_tool_write" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        set {
            name = "ai_file_text"
            value = has(ai_args, "text") ? get(ai_args, "text") : ""
        }
        run {
            steps = "ai_file_keep"
        }
    }
    # ai_file_text is kept as the file ai_file_name. A .hcl text is checked first: one that is not a page this reader
    # can open is not written, and the model gets why. The file is removed and written anew, so nothing of a longer
    # old text is left behind it. When the file is this page's own, the page shows it at once and keeps its values.
    steps "ai_file_keep" {
        set {
            name = "ai_file_check"
            value = ""
        }
        if {
            when = ends_with(ai_file_name, ".hcl")
            call {
                name = "hcl.check"
                text = ai_file_text
                into = "ai_file_check"
            }
        }
        if {
            when = ai_file_check != ""
            set {
                name = "ai_result"
                value = "error: nothing was written: ${ai_file_check}"
            }
            else {
                # The file as it is now goes into the checkpoint of the message being answered, the first time that
                # message changes it, before anything is written: Undo puts it back. The file's bytes are kept
                # first and its line in the head after them, so a line always has its file.
                if {
                    when = ai_point_file != ""
                    call {
                        name = "file.size"
                        file = ai_point_file
                        into = "ai_point_size"
                    }
                    call {
                        name = "file.read"
                        file = ai_point_file
                        at = 0
                        count = max(0, ai_point_size)
                        into = "ai_point_bytes"
                    }
                    set {
                        name = "ai_point_lines"
                        value = split(ai_point_bytes, "\n")
                    }
                    set {
                        name = "ai_point_known"
                        value = false
                    }
                    for {
                        over = range(1, size(ai_point_lines))
                        as = "k"
                        if {
                            when = last(split(ai_point_lines[k], "\t")) == ai_file_name
                            set {
                                name = "ai_point_known"
                                value = true
                            }
                        }
                    }
                    if {
                        when = !ai_point_known
                        call {
                            name = "file.size"
                            file = ai_file_name
                            into = "ai_point_size"
                        }
                        if {
                            when = ai_point_size > 0
                            call {
                                name = "file.read"
                                file = ai_file_name
                                at = 0
                                count = ai_point_size
                                into = "ai_point_bytes"
                            }
                            call {
                                name = "file.delete"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                            }
                            call {
                                name = "file.write"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                                at = 0
                                body = ai_point_bytes
                            }
                            call {
                                name = "file.close"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                            }
                        }
                        call {
                            name = "file.append"
                            file = ai_point_file
                            body = "\n${ai_point_size}\t${ai_file_name}"
                        }
                    }
                    set {
                        name = "ai_point_bytes"
                        value = ""
                    }
                    set {
                        name = "ai_point_lines"
                        value = []
                    }
                }
                call {
                    name = "file.delete"
                    file = ai_file_name
                }
                call {
                    name = "file.write"
                    file = ai_file_name
                    at = 0
                    body = ai_file_text
                }
                call {
                    name = "file.close"
                    file = ai_file_name
                }
                set {
                    name = "ai_result"
                    value = "ok: ${ai_file_name} is written"
                }
                # A page's file that was kept is read again wherever that page is open, this page or another one.
                if {
                    when = ends_with(ai_file_name, ".hcl")
                    reload {
                        screen = substr(ai_file_name, 0, len(ai_file_name) - 4)
                    }
                    set {
                        name = "ai_result"
                        value = "ok: ${ai_file_name} is written, and where its page is open it shows the new text"
                    }
                }
            }
        }
        set {
            name = "ai_file_text"
            value = ""
        }
    }

    # The chat that was last open is opened again, when it is still kept; else the panel is empty.
    steps "ai_open_last" {
        set {
            name = "ai_session"
            value = ai_last_open
        }
        set {
            name = "ai_error"
            value = ""
        }
        if {
            when = ai_session != ""
            call {
                name = "table.read"
                table = "stories.chat_head.${ai_session}"
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
            if {
                when = size(chat_heads) == 0
                set {
                    name = "ai_session"
                    value = ""
                }
            }
        }
        run {
            steps = "ai_load"
        }
    }

    # The chats are found by the names of their chat_head tables and listed newest first.
    steps "ai_history" {
        call {
            name = "table.list"
            prefix = "stories.chat_head."
            into = "chat_names"
        }
        set {
            name = "ai_chats"
            value = []
        }
        for {
            over = chat_names
            as = "chat_name"
            call {
                name = "table.read"
                table = chat_name
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
            if {
                when = size(chat_heads) > 0
                set {
                    name = "ai_chats"
                    value = append(ai_chats, { id = replace(chat_name, "stories.chat_head.", ""), title = chat_heads[0].title, updated = chat_heads[0].updated, first = chat_heads[0].first })
                }
            }
        }
        set {
            name = "ai_chats"
            value = reverse(sort_by(ai_chats, "updated"))
        }
    }

    # The model writes the name of the chat being started, from its first message. The name goes into the chat's
    # head when it comes, while that chat is still the open one.
    steps "ai_name" {
        set {
            name = "ai_title_for"
            value = ai_session
        }
        set {
            name = "ai_title_new"
            value = ""
        }
        set {
            name = "ai_title_error"
            value = ""
        }
        call {
            name = "koog.agent.run"
            provider = ai_model.provider
            # The model's address and the key are the device's own when it keeps them (stories.ai.url, claude.api):
            # the key is read here, when the call is made, and is never held in a state of the page.
            url = kept("stories.ai.url") == "" ? ai_model.url : kept("stories.ai.url")
            key = kept("claude.api") == "" ? ai_model.key : kept("claude.api")
            # Anthropic lets a page in a browser call it only when the request carries this header.
            headers = { "anthropic-dangerous-direct-browser-access" = "true" }
            model = ai_title_model.model
            context_length = ai_title_model.context_length
            max_output_tokens = ai_title_model.max_output_tokens
            system = ai_title_system
            system_cache = false
            max_agent_iterations = 5
            tools = []
            input = ai_sent
            error_into = "ai_title_error"
            into = "ai_title_got"
        }
        if {
            when = ai_title_got != ""
            set {
                name = "ai_title_new"
                value = ai_title_got
            }
            if {
                when = ai_session == ai_title_for
                call {
                    name = "table.write"
                    table = "stories.chat_head.${ai_session}"
                    as = "chat_head"
                    row = 1
                    set = { title = ai_title_new }
                }
                set {
                    name = "ai_title"
                    value = ai_title_new
                }
            }
        }
    }

    # The open chat is read from the device and laid out for drawing: what the AI did between two
    # messages is gathered into one steps item.
    steps "ai_load" {
        if {
            when = ai_loaded != ai_session
            set {
                name = "ai_pinned"
                value = true
            }
            set {
                name = "ai_loaded"
                value = ai_session
            }
        }
        set {
            name = "ai_turns"
            value = []
        }
        set {
            name = "chat_heads"
            value = []
        }
        if {
            when = ai_session != ""
            call {
                name = "koog.chat_history_provider.load"
                table = "stories.messages.${ai_session}"
                conversation_id = ai_session
                into = "ai_turns"
            }
            call {
                name = "table.read"
                table = "stories.chat_head.${ai_session}"
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
        }
        set {
            name = "ai_title"
            value = size(chat_heads) == 0 ? "" : chat_heads[0].title
        }
        set {
            name = "ai_first"
            value = size(chat_heads) == 0 ? "" : chat_heads[0].first
        }
        set {
            name = "ai_items"
            value = []
        }
        set {
            name = "ai_users"
            value = 0
        }
        set {
            name = "ai_ended"
            value = true
        }
        for {
            over = ai_turns
            as = "turn"
            # A request has ended when the model's last message calls no tool.
            if {
                when = role(turn) == "Assistant"
                set {
                    name = "ai_ended"
                    value = true
                }
            }
            for {
                over = parts(turn)
                as = "part"
                # What the model was told about a request that did not finish is not the user's own words: it is not drawn.
                if {
                    when = role(turn) == "User" && text(part) != null && text(part) != ai_unfinished
                    set {
                        name = "ai_users"
                        value = ai_users + 1
                    }
                    set {
                        name = "ai_asked"
                        value = text(part)
                    }
                    set {
                        name = "ai_items"
                        value = append(ai_items, { kind = "you", text = text(part) })
                    }
                    set {
                        name = "ai_ended"
                        value = false
                    }
                }
                # A request that did not finish is not counted: the message after it takes its number, and so the
                # checkpoint it made, and Undo goes back to before the first try.
                if {
                    when = role(turn) == "User" && text(part) == ai_unfinished
                    set {
                        name = "ai_users"
                        value = ai_users - 1
                    }
                    set {
                        name = "ai_ended"
                        value = true
                    }
                }
                # An answer knows which of the user's messages it answers, by number and by what it said.
                if {
                    when = role(turn) == "Assistant" && text(part) != null
                    set {
                        name = "ai_items"
                        value = append(ai_items, { kind = "ai", text = text(part), message = ai_users, asked = ai_asked, undo = false })
                    }
                }
                if {
                    when = tool(part) != null
                    if {
                        when = size(ai_items) == 0 || last(ai_items).kind != "steps"
                        set {
                            name = "ai_items"
                            value = append(ai_items, { kind = "steps", steps = [], count = 0, failed = 0 })
                        }
                    }
                    if {
                        when = args(part) != null
                        set {
                            name = "ai_items"
                            value = set_at(ai_items, size(ai_items) - 1, put(last(ai_items), "count", last(ai_items).count + 1))
                        }
                        set {
                            name = "ai_ended"
                            value = false
                        }
                    }
                    # A step is named by its tool, once its result is known.
                    if {
                        when = output(part) != null
                        if {
                            when = is_error(part) || starts_with(output(part), "error")
                            set {
                                name = "ai_items"
                                value = set_at(ai_items, size(ai_items) - 1, put(put(last(ai_items), "steps", append(last(ai_items).steps, "A step failed")), "failed", last(ai_items).failed + 1))
                            }
                            else {
                                set {
                                    name = "ai_items"
                                    value = set_at(ai_items, size(ai_items) - 1, put(last(ai_items), "steps", append(last(ai_items).steps, get(ai_step_names, tool(part)))))
                                }
                            }
                        }
                    }
                }
            }
        }
        # A step that got no result did not finish: it is drawn as a failed one, which is what the model is told of it.
        if {
            when = size(ai_items) > 0 && last(ai_items).kind == "steps"
            for {
                over = range(size(last(ai_items).steps), last(ai_items).count)
                as = "unanswered"
                set {
                    name = "ai_items"
                    value = set_at(ai_items, size(ai_items) - 1, put(put(last(ai_items), "steps", append(last(ai_items).steps, "A step failed")), "failed", last(ai_items).failed + 1))
                }
            }
        }
        # The same for a request at the talk's end that did not finish, which the model has not been told about yet.
        if {
            when = !ai_ended && ai_users > 0
            set {
                name = "ai_users"
                value = ai_users - 1
            }
        }
        # Undo is offered under the last answer to a message that has a checkpoint.
        for {
            over = range(0, size(ai_items))
            as = "i"
            if {
                when = ai_items[i].kind == "ai"
                if {
                    when = i == size(ai_items) - 1 ? true : ai_items[i + 1].kind == "you"
                    call {
                        name = "file.size"
                        file = "stories.checkpoint.${ai_session}.${ai_items[i].message}"
                        into = "ai_point_size"
                    }
                    if {
                        when = ai_point_size > 0
                        set {
                            name = "ai_items"
                            value = set_at(ai_items, i, put(ai_items[i], "undo", true))
                        }
                    }
                }
            }
        }
    }

    # The mark that an answer was copied shows for two seconds.
    steps "ai_copied_done" {
        wait {
            millis = 2000
        }
        set {
            name = "ai_copied"
            value = -1
        }
    }
    # Undo, as restoring a checkpoint does: everything is put back as it was before message ai_undo, and the
    # checkpoints from that message on are removed.
    steps "ai_restore" {
        # The chat's table is cut to the size it had before that message: the first line of the checkpoint's head.
        set {
            name = "ai_point_head"
            value = "stories.checkpoint.${ai_session}.${ai_undo}"
        }
        call {
            name = "file.size"
            file = ai_point_head
            into = "ai_point_size"
        }
        if {
            when = ai_point_size > 0 && ai_session != ""
            call {
                name = "file.read"
                file = ai_point_head
                at = 0
                count = ai_point_size
                into = "ai_point_bytes"
            }
            call {
                name = "table.cut"
                table = "stories.messages.${ai_session}"
                size = number(first(split(ai_point_bytes, "\n")))
            }
        }
        # The files the AI changed are put back, the newest message's first and that message's last, so each file ends
        # as it was before that message: one that was not there is removed, one that was is written as it was, and a
        # page whose file it is shows it at once wherever it is open. Each checkpoint is removed as it is put back.
        set {
            name = "ai_point_known"
            value = false
        }
        for {
            over = range(0, ai_users + 2 - ai_undo)
            as = "back"
            set {
                name = "ai_point_head"
                value = "stories.checkpoint.${ai_session}.${ai_users + 1 - back}"
            }
            call {
                name = "file.size"
                file = ai_point_head
                into = "ai_point_size"
            }
            if {
                when = ai_point_size > 0
                call {
                    name = "file.read"
                    file = ai_point_head
                    at = 0
                    count = ai_point_size
                    into = "ai_point_bytes"
                }
                set {
                    name = "ai_point_lines"
                    value = split(ai_point_bytes, "\n")
                }
                for {
                    over = range(1, size(ai_point_lines))
                    as = "k"
                    set {
                        name = "ai_file_name"
                        value = last(split(ai_point_lines[k], "\t"))
                    }
                    set {
                        name = "ai_point_size"
                        value = number(first(split(ai_point_lines[k], "\t")))
                    }
                    call {
                        name = "file.delete"
                        file = ai_file_name
                    }
                    if {
                        when = ai_point_size >= 0
                        set {
                            name = "ai_point_bytes"
                            value = ""
                        }
                        if {
                            when = ai_point_size > 0
                            call {
                                name = "file.read"
                                file = "${ai_point_head}.${k}"
                                at = 0
                                count = ai_point_size
                                into = "ai_point_bytes"
                            }
                        }
                        call {
                            name = "file.write"
                            file = ai_file_name
                            at = 0
                            body = ai_point_bytes
                        }
                        call {
                            name = "file.close"
                            file = ai_file_name
                        }
                        if {
                            when = ends_with(ai_file_name, ".hcl")
                            reload {
                                screen = substr(ai_file_name, 0, len(ai_file_name) - 4)
                            }
                        }
                    }
                    call {
                        name = "file.delete"
                        file = "${ai_point_head}.${k}"
                    }
                }
                call {
                    name = "file.delete"
                    file = ai_point_head
                }
            }
            # The storyboard's row is put back as a checkpoint keeps it: the oldest one that keeps a row is the last put back.
            call {
                name = "file.size"
                file = "${ai_point_head}.row"
                into = "ai_point_size"
            }
            if {
                when = ai_point_size > 0
                call {
                    name = "file.read"
                    file = "${ai_point_head}.row"
                    at = 0
                    count = 508144
                    into = "ai_row"
                }
                # The row goes back to the storyboard it is of, found by its id (the row's first 16 bytes), whichever
                # storyboard is open now. A storyboard this device no longer keeps gets nothing back.
                call {
                    name = "table.size"
                    table = "stories.storyboard"
                    into = "ai_row_table"
                }
                for {
                    over = range(0, floor(max(0, ai_row_table) / 508144))
                    as = "place"
                    call {
                        name = "table.read"
                        table = "stories.storyboard"
                        at = place * 508144
                        count = 16
                        into = "ai_row_id"
                    }
                    if {
                        when = bytes_number(ai_row_id, 0, 4) == bytes_number(ai_row, 0, 4) && bytes_number(ai_row_id, 4, 4) == bytes_number(ai_row, 4, 4) && bytes_number(ai_row_id, 8, 4) == bytes_number(ai_row, 8, 4) && bytes_number(ai_row_id, 12, 4) == bytes_number(ai_row, 12, 4)
                        call {
                            name = "table.write"
                            table = "stories.storyboard"
                            at = place * 508144
                            body = ai_row
                        }
                        set {
                            name = "ai_row_places"
                            value = contains(ai_row_places, place) ? ai_row_places : append(ai_row_places, place)
                        }
                        set {
                            name = "ai_point_known"
                            value = true
                        }
                    }
                }
                set {
                    name = "ai_row"
                    value = ""
                }
            }
            call {
                name = "file.delete"
                file = "${ai_point_head}.row"
            }
        }
        # A row that was put back is queued once, as the whole row.
        if {
            when = ai_point_known
            for {
                over = ai_row_places
                as = "place"
                call {
                    name = "table.append"
                    table = "stories.queue"
                    body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards", table = "stories.storyboard", row = place, row_size = 508144 })
                }
            }
            set {
                name = "ai_row_places"
                value = []
            }
        }
        set {
            name = "ai_point_bytes"
            value = ""
        }
        set {
            name = "ai_point_lines"
            value = []
        }
        set {
            name = "ai_file_name"
            value = ""
        }
        set {
            name = "ai_failed_point"
            value = false
        }
        set {
            name = "ai_undo"
            value = 0
        }
        # A chat cut back to nothing is no chat: its tables are removed and the panel is empty.
        if {
            when = ai_session != ""
            call {
                name = "table.size"
                table = "stories.messages.${ai_session}"
                into = "ai_point_size"
            }
            if {
                when = ai_point_size == 0
                call {
                    name = "table.delete"
                    table = "stories.messages.${ai_session}"
                }
                call {
                    name = "table.delete"
                    table = "stories.chat_head.${ai_session}"
                }
                set {
                    name = "ai_session"
                    value = ""
                }
                set {
                    name = "ai_last_open"
                    value = ""
                }
            }
        }
        run {
            steps = "read_board"
        }
        run {
            steps = "scrub"
        }
        run {
            steps = "ai_load"
        }
    }
    # Koog's hook for each frame of the answer being written: a frame with text is one more piece of the answer, put
    # into the flow the Markdown part draws from. Only sets, so the reader runs it for a frame without making anything.
    # Koog's tool events, as they happen: the tool starting is the one running now; one that ended is a step done, by
    # its tool's name, or a failed step when Koog says it failed or its result is an error.
    steps "ai_tool_starting" {
        set {
            name = "ai_running"
            value = tool_name
        }
    }
    steps "ai_tool_completed" {
        set {
            name = "ai_done"
            value = append(ai_done, starts_with(str(tool_result), "error") ? "A step failed" : get(ai_step_names, tool_name))
        }
        set {
            name = "ai_running"
            value = ""
        }
    }
    steps "ai_tool_failed" {
        set {
            name = "ai_done"
            value = append(ai_done, "A step failed")
        }
        set {
            name = "ai_running"
            value = ""
        }
    }
    steps "ai_frame" {
        if {
            when = it != null
            set {
                name = "ai_streaming"
                value = try_emit(ai_chunks, it)
            }
        }
    }
    # What was typed is sent: the request runs in the background, so Stop can end it. A line that starts with "/" is a
    # command and never a message: nothing of it is kept in the talk or sent to the model, and what it answered is
    # ai_note, the line above the box. "/set key value" keeps that setting on this device, where kept(key) reads it: the
    # key is the first word after /set and the value all that follows it. A /set that lacks one of them, and any other
    # command, changes nothing and stays in the box to be mended.
    steps "ai_ask" {
        if {
            when = starts_with(trim(ai_text), "/")
            if {
                when = split(trim(ai_text), " ")[0] == "/set"
                if {
                    when = size(split(trim(ai_text), " ")) >= 3 && split(trim(ai_text), " ")[1] != ""
                    call {
                        name = "kv.set"
                        key = split(trim(ai_text), " ")[1]
                        value = trim(substr(trim(ai_text), size("/set ") + size(split(trim(ai_text), " ")[1]), size(trim(ai_text))))
                    }
                    set {
                        name = "ai_note"
                        value = "Kept ${split(trim(ai_text), " ")[1]}"
                    }
                    set {
                        name = "ai_text"
                        value = ""
                    }
                    else {
                        set {
                            name = "ai_note"
                            value = "Use: /set key value"
                        }
                    }
                }
                else {
                    set {
                        name = "ai_note"
                        value = "Unknown command: ${split(trim(ai_text), " ")[0]}"
                    }
                }
            }
        }
        if {
            when = !blank(ai_text) && !ai_busy && !starts_with(trim(ai_text), "/")
            set {
                name = "ai_note"
                value = ""
            }
            set {
                name = "ai_pinned"
                value = true
            }
            set {
                name = "ai_sent"
                value = ai_text
            }
            set {
                name = "ai_text"
                value = ""
            }
            launch {
                name = "stories_ai"
                steps = "ai_send"
            }
        }
    }

    # One request to the model, as Koog's agent: it looks at this page and changes it with the tools until it has
    # done what was asked. Koog keeps the talk in the device's table as it goes and tries a failed call again; a request
    # that still fails says why in ai_error. What it did is kept as far as it got, and it can be sent again.
    steps "ai_send" {
        set {
            name = "ai_busy"
            value = true
        }
        set {
            name = "ai_error"
            value = ""
        }
        set {
            name = "ai_done"
            value = []
        }
        set {
            name = "ai_running"
            value = ""
        }
        set {
            name = "ai_chunks"
            value = mutable_shared_flow(100000)
        }
        set {
            name = "ai_streaming"
            value = false
        }
        # A first message starts a chat: it gets a new id and its head at once, so it is the open chat from now on,
        # whatever becomes of the request. Its name is asked for beside it.
        if {
            when = ai_session == ""
            set {
                name = "ai_session"
                value = uuid()
            }
            set {
                name = "ai_loaded"
                value = ai_session
            }
            set {
                name = "ai_title"
                value = ""
            }
            set {
                name = "ai_first"
                value = ai_sent
            }
            set {
                name = "ai_last_open"
                value = ai_session
            }
            call {
                name = "table.write"
                table = "stories.chat_head.${ai_session}"
                as = "chat_head"
                row = 1
                body = record("chat_head", { title = ai_title, first = ai_first, updated = now() })
            }
            launch {
                name = "stories_ai_title"
                steps = "ai_name"
            }
        }
        # A checkpoint, as an editor that works with an AI keeps one before each request: its head, holding the size the
        # chat's table has now, before this message is in it. A request sent again after it failed keeps the checkpoint
        # it has, so Undo goes back to before the first try.
        set {
            name = "ai_point_made"
            value = false
        }
        set {
            name = "ai_failed_point"
            value = false
        }
        set {
            name = "ai_point_file"
            value = "stories.checkpoint.${ai_session}.${ai_users + 1}"
        }
        call {
            name = "file.size"
            file = ai_point_file
            into = "ai_point_size"
        }
        if {
            when = ai_point_size <= 0
            call {
                name = "table.size"
                table = "stories.messages.${ai_session}"
                into = "ai_point_size"
            }
            call {
                name = "file.delete"
                file = ai_point_file
            }
            call {
                name = "file.write"
                file = ai_point_file
                at = 0
                body = "${max(0, ai_point_size)}"
            }
            call {
                name = "file.close"
                file = ai_point_file
            }
            set {
                name = "ai_point_made"
                value = true
            }
        }
        # The storyboard's row as it is now, before this message changes anything, is kept beside the head when the
        # checkpoint keeps none yet.
        if {
            when = storyboard_row > 0
            call {
                name = "file.size"
                file = "${ai_point_file}.row"
                into = "ai_point_size"
            }
            if {
                when = ai_point_size <= 0
                call {
                    name = "table.read"
                    table = "stories.storyboard"
                    at = (storyboard_row - 1) * 508144
                    count = 508144
                    into = "ai_row"
                }
                call {
                    name = "file.write"
                    file = "${ai_point_file}.row"
                    at = 0
                    body = ai_row
                }
                call {
                    name = "file.close"
                    file = "${ai_point_file}.row"
                }
                set {
                    name = "ai_row"
                    value = ""
                }
            }
        }
        call {
            name = "reader.grammar"
            into = "ai_names"
        }
        call {
            name = "koog.agent.run"
            provider = ai_model.provider
            # The model's address and the key are the device's own when it keeps them (stories.ai.url, claude.api):
            # the key is read here, when the call is made, and is never held in a state of the page.
            url = kept("stories.ai.url") == "" ? ai_model.url : kept("stories.ai.url")
            key = kept("claude.api") == "" ? ai_model.key : kept("claude.api")
            # Anthropic lets a page in a browser call it only when the request carries this header.
            headers = { "anthropic-dangerous-direct-browser-access" = "true" }
            model = ai_model.model
            context_length = ai_model.context_length
            max_output_tokens = ai_model.max_output_tokens
            system = "${ai_system}\nThe reader's names.\n${ai_names}"
            system_cache = true
            cache_control = "Default"
            tools = ai_tools
            input = ai_sent
            session = ai_session
            chat_memory = { table = "stories.messages.${ai_session}", unfinished = ai_unfinished }
            retry = { max_attempts = 3 }
            streaming = true
            on_llm_streaming_frame_received = "ai_frame"
            on_tool_call_starting = "ai_tool_starting"
            on_tool_call_completed = "ai_tool_completed"
            on_tool_call_failed = "ai_tool_failed"
            error_into = "ai_error"
            into = "ai_answer"
        }
        # A request that left the storyboard's row as it was keeps no row in its checkpoint, whether this request kept
        # it or one that was stopped did.
        set {
            name = "ai_point_size"
            value = 0
        }
        if {
            when = storyboard_row > 0
            # Only a row that was kept is compared: a request that began with no storyboard open kept none, though
            # one is open now that the model made it.
            call {
                name = "file.size"
                file = "${ai_point_file}.row"
                into = "ai_point_size"
            }
            if {
                when = ai_point_size > 0
                call {
                    name = "table.read"
                    table = "stories.storyboard"
                    at = (storyboard_row - 1) * 508144
                    count = 508144
                    into = "ai_row"
                }
                call {
                    name = "file.read"
                    file = "${ai_point_file}.row"
                    at = 0
                    count = 508144
                    into = "ai_row_before"
                }
                if {
                    when = ai_row == ai_row_before
                    call {
                        name = "file.delete"
                        file = "${ai_point_file}.row"
                    }
                }
                set {
                    name = "ai_row"
                    value = ""
                }
                set {
                    name = "ai_row_before"
                    value = ""
                }
            }
            call {
                name = "file.size"
                file = "${ai_point_file}.row"
                into = "ai_point_size"
            }
        }
        # A checkpoint with nothing to put back is removed: its head names no file and it keeps no row. A request that
        # failed after it changed something keeps its checkpoint, and Undo is offered beside Retry.
        if {
            when = ai_point_size <= 0
            call {
                name = "file.size"
                file = ai_point_file
                into = "ai_point_size"
            }
            call {
                name = "file.read"
                file = ai_point_file
                at = 0
                count = max(0, ai_point_size)
                into = "ai_point_bytes"
            }
            if {
                when = size(split(ai_point_bytes, "\n")) == 1
                call {
                    name = "file.delete"
                    file = ai_point_file
                }
            }
            set {
                name = "ai_point_bytes"
                value = ""
            }
        }
        call {
            name = "file.size"
            file = ai_point_file
            into = "ai_point_size"
        }
        set {
            name = "ai_failed_point"
            value = ai_error != "" && ai_point_size > 0
        }
        # An answered chat's head is written: its name, what was said first, and now as when it was last answered.
        if {
            when = ai_error == "" && ai_session != ""
            call {
                name = "table.write"
                table = "stories.chat_head.${ai_session}"
                as = "chat_head"
                row = 1
                body = record("chat_head", { title = ai_title, first = ai_first, updated = now() })
            }
        }
        run {
            steps = "ai_load"
        }
        set {
            name = "ai_busy"
            value = false
        }
    }

    # Every slot's start and length as they are now are written into the device's table, and each change queued.
    steps "save_reel" {
        for {
            over = range(0, size(slots))
            as = "sl"
            call {
                name = "table.write"
                table = "stories.storyboard"
                at = (storyboard_row - 1) * 508144 + 280528 + sl * 40
                body = bytes_put_number(bytes_put_number(bytes_new(16), 0, 8, slots[sl].start_ms), 8, 8, slots[sl].duration_ms)
            }
            call {
                name = "table.append"
                table = "stories.queue"
                body = record("queued", { method = "PATCH", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/reel/${sl}/reel_start_ms?value=${slots[sl].start_ms}" })
            }
            call {
                name = "table.append"
                table = "stories.queue"
                body = record("queued", { method = "PATCH", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/reel/${sl}/duration_ms?value=${slots[sl].duration_ms}" })
            }
        }
    }

    # The slots share the sound's length evenly, back to back, as "Distribute frames evenly" does in Boords.
    steps "spread_evenly" {
        for {
            over = range(0, size(slots))
            as = "sl"
            set {
                name = "slots"
                value = set_at(slots, sl, {
                    shot = slots[sl].shot,
                    start_ms = sl * max(new_slot_ms, floor(duration_ms / size(slots))),
                    duration_ms = max(new_slot_ms, floor(duration_ms / size(slots))),
                    end_ms = (sl + 1) * max(new_slot_ms, floor(duration_ms / size(slots)))
                })
            }
        }
        run {
            steps = "measure"
        }
        run {
            steps = "save_reel"
        }
    }

    load {
        run {
            steps = "fetch"
        }
        # The timeline starts empty: clips an earlier visit put on it are taken off.
        for {
            over = timeline_video_handles()
            as = "old"
            call {
                name = "timeline.remove_clip"
                handle = old
            }
        }
        run {
            steps = "open_storyboard"
        }
        run {
            steps = "ai_open_last"
        }
        set {
            name = "loaded"
            value = true
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Stories"
            subtitle = storyboard_row == 0 ? "No storyboard yet" : (size(slots) == 1 ? "1 shot on the reel" : "${size(slots)} shots on the reel")
            actions {
                # On a wide window the transport sits in the bar.
                if {
                    when = is_width_at_least_breakpoint(width_dp_expanded_lower_bound())
                    text {
                        value = "${floor(audio_engine_current_ms() / 60000)}:${pad(str(floor(audio_engine_current_ms() / 1000) % 60), 2)}.${floor(audio_engine_current_ms() % 1000 / 100)}"
                        style = "label_large"
                        font = "monospace"
                        color = "on_surface_variant"
                        padding_horizontal = 12
                    }
                    slider {
                        width = 260
                        value = min(timeline_ms, audio_engine_current_ms())
                        min = 0
                        max = max(1, timeline_ms)
                        description = "Scrub the storyboard"
                        on_change {
                            set {
                                name = "scrub_ms"
                                value = it
                            }
                            run {
                                steps = "scrub"
                            }
                        }
                    }
                    icon_button {
                        icon = audio_engine_is_playing() ? "Pause" : "PlayArrow"
                        description = audio_engine_is_playing() ? "Pause" : "Play"
                        filled = true
                        on_click {
                            if {
                                when = audio_engine_is_playing()
                                call {
                                    name = "audio_engine.pause"
                                }
                                else {
                                    call {
                                        name = "audio_engine.play"
                                    }
                                }
                            }
                        }
                    }
                }
                icon_button {
                    icon = "Folder"
                    description = "Storyboards"
                    on_click {
                        set {
                            name = "storyboards_open"
                            value = true
                        }
                    }
                }
            }
        }

        # The timeline, along the bottom on every size of window: the ruler, the sound and the reel's one row of shots.
        bottom_bar {
            surface {
                fill_max_width = true
                color = "surface_container"
                shadow = 8
                constraints {
                    fill_max_width = true
                    height = 188
                    nav_bars_padding = true
                    into = "timeline_width"
                    # One under the other, so a tap on the top row is never taken by the scrolling part.
                    column {
                        fill_max_size = true
                        box {
                            fill_max_width = true
                            height = 40
                            row {
                                fill_max_size = true
                                padding_start = 16
                                padding_end = 8
                                align = "center"
                                text {
                                    weight = 1
                                    value = "Reel"
                                    style = "label_large"
                                    max_lines = 1
                                }
                                text_button {
                                    label = "Spread evenly"
                                    enabled = size(slots) > 0 && duration_ms > 0
                                    on_click {
                                        run {
                                            steps = "spread_evenly"
                                        }
                                    }
                                }
                            }
                        }
                        box {
                            fill_max_width = true
                            height = 148
                            scroll_x = "timeline"
                            box {
                                width = max(timeline_ms / 1000 * px_per_second + 32, timeline_width)
                                fill_max_height = true
                                padding_horizontal = 16
                                # The ruler: a tap on it moves the playhead there.
                                box {
                                    width = timeline_ms / 1000 * px_per_second
                                    height = 32
                                    on_tap {
                                        set {
                                            name = "scrub_ms"
                                            value = tap_x / px_per_second * 1000
                                        }
                                        run {
                                            steps = "scrub"
                                        }
                                    }
                                }
                                for {
                                    over = range(0, floor(timeline_ms / 1000) + 1)
                                    as = "second"
                                    text {
                                        offset_x = second * px_per_second + 4
                                        offset_y = 4
                                        value = "${floor(second / 60)}:${pad(str(second % 60), 2)}"
                                        style = "label_small"
                                        color = "on_surface_variant"
                                    }
                                    box {
                                        offset_x = second * px_per_second
                                        offset_y = 24
                                        width = 2
                                        height = 8
                                        background = "on_surface_variant@0.5"
                                    }
                                }
                                box {
                                    offset_y = 32
                                    width = timeline_ms / 1000 * px_per_second
                                    height = 1
                                    background = "outline_variant"
                                }
                                # The sound's waveform, when the storyboard has a sound.
                                if {
                                    when = sound_file != ""
                                    box {
                                        offset_y = 40
                                        width = duration_ms / 1000 * px_per_second - 2
                                        height = 36
                                        shape = "rounded:4"
                                        background = "surface_container_highest"
                                        bars {
                                            fill_max_size = true
                                            values = track_peaks
                                            color = "primary"
                                        }
                                    }
                                }
                                # The reel: each block is one slot, a shot on the master clock. A tap moves the playhead
                                # to its start. Dragging its right edge makes it longer or shorter, and the slots after it
                                # move along.
                                for {
                                    over = range(0, size(slots))
                                    as = "sl"
                                    box {
                                        offset_x = slots[sl].start_ms / 1000 * px_per_second
                                        offset_y = 84
                                        width = slots[sl].duration_ms / 1000 * px_per_second - 2
                                        height = 48
                                        shape = "rounded:6"
                                        background = "tertiary_container"
                                        border = sl == current_slot ? 2 : 1
                                        border_color = sl == current_slot ? "primary" : "on_tertiary_container@0.3"
                                        on_click {
                                            set {
                                                name = "scrub_ms"
                                                value = slots[sl].start_ms
                                            }
                                            run {
                                                steps = "scrub"
                                            }
                                        }
                                        # The colour of the shot's scene.
                                        if {
                                            when = slots[sl].shot >= 0 && shots[slots[sl].shot].scene >= 0
                                            box {
                                                fill_max_width = true
                                                height = 4
                                                background = scenes[shots[slots[sl].shot].scene].color
                                            }
                                        }
                                        # The name sits at the block's start, as a clip's name does in an editor.
                                        text {
                                            align = "center_start"
                                            padding_start = 8
                                            padding_end = 24
                                            value = "Shot ${slots[sl].shot + 1} · ${floor(slots[sl].duration_ms / 100) / 10}s"
                                            style = "label_medium"
                                            color = "on_tertiary_container"
                                            max_lines = 1
                                        }
                                        # The edge to drag. The lengths and starts are sent to the server when the drag
                                        # ends.
                                        box {
                                            align = "center_end"
                                            width = 20
                                            fill_max_height = true
                                            content_align = "center"
                                            drag = "horizontal"
                                            on_drag {
                                                set {
                                                    name = "moved_ms"
                                                    value = max(new_slot_ms, floor(slots[sl].duration_ms + delta_x / px_per_second * 1000)) - slots[sl].duration_ms
                                                }
                                                set {
                                                    name = "slots"
                                                    value = set_at(slots, sl, put(put(slots[sl], "duration_ms", slots[sl].duration_ms + moved_ms), "end_ms", slots[sl].end_ms + moved_ms))
                                                }
                                                for {
                                                    over = range(sl + 1, size(slots))
                                                    as = "later"
                                                    set {
                                                        name = "slots"
                                                        value = set_at(slots, later, put(put(slots[later], "start_ms", slots[later].start_ms + moved_ms), "end_ms", slots[later].end_ms + moved_ms))
                                                    }
                                                }
                                                run {
                                                    steps = "measure"
                                                }
                                            }
                                            on_drag_end {
                                                run {
                                                    steps = "save_reel"
                                                }
                                            }
                                            icon {
                                                name = "DragIndicator"
                                                description = "Change the length of Shot ${slots[sl].shot + 1}"
                                                size = 16
                                                tint = "on_tertiary_container"
                                            }
                                        }
                                    }
                                }
                                # The playhead, over everything: dragging it scrubs.
                                box {
                                    offset_x = audio_engine_current_ms() / 1000 * px_per_second - 15
                                    width = 30
                                    fill_max_height = true
                                    drag = "horizontal"
                                    on_drag {
                                        set {
                                            name = "scrub_ms"
                                            value = audio_engine_current_ms() + delta_x / px_per_second * 1000
                                        }
                                        run {
                                            steps = "scrub"
                                        }
                                    }
                                    box {
                                        offset_x = 14
                                        width = 2
                                        fill_max_height = true
                                        background = "error"
                                    }
                                    box {
                                        offset_x = 10
                                        size = 10
                                        shape = "corners:0,0,5,5"
                                        background = "error"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        constraints {
            fill_max_size = true

            # Ten times a second while the count moves: which slot the playhead is in, the timeline brought to the
            # playhead when it has left the part on screen, and a stop at the end.
            effect {
                keys = [floor(audio_engine_current_ms() / 100), size(slots)]
                set {
                    name = "found"
                    value = -1
                }
                for {
                    over = range(0, size(slots))
                    as = "sl"
                    if {
                        when = audio_engine_current_ms() >= slots[sl].start_ms && audio_engine_current_ms() < slots[sl].end_ms
                        set {
                            name = "found"
                            value = sl
                        }
                    }
                }
                if {
                    when = found != current_slot
                    set {
                        name = "current_slot"
                        value = found
                    }
                }
                if {
                    when = audio_engine_current_ms() / 1000 * px_per_second < scroll_offset("timeline") || audio_engine_current_ms() / 1000 * px_per_second > scroll_offset("timeline") + timeline_width - 32
                    scroll_to {
                        scroll = "timeline"
                        offset = max(0, audio_engine_current_ms() / 1000 * px_per_second - 32)
                    }
                }
                if {
                    when = audio_engine_is_playing() && audio_engine_current_ms() >= timeline_ms
                    call {
                        name = "audio_engine.pause"
                    }
                    call {
                        name = "audio_engine.seek_ms"
                        ms = 0
                    }
                }
            }

            # The videos follow the reel: whenever a slot's place or length changes, by hand or by the AI, whenever a
            # video comes onto this device, and once the storyboard's media has been looked for, the clips are placed
            # again.
            effect {
                keys = [media_ready, slots, kept_videos]
                if {
                    when = media_ready
                    run {
                        steps = "place_videos"
                    }
                }
            }

            # The talk follows its newest line only while the reader is at its end, as chats do: scrolling up to read
            # stops it, and sending a message, opening a chat or the jump button starts it again. ai_pinned turns true at
            # the end of the talk, and false only when the last scroll was upward: a talk that grew is not a scroll up.
            effect {
                keys = [floor(scroll_offset("ai")), last_scrolled_backward("ai")]
                if {
                    when = scroll_max("ai") - scroll_offset("ai") < 24
                    set {
                        name = "ai_pinned"
                        value = true
                    }
                    else {
                        if {
                            when = last_scrolled_backward("ai")
                            set {
                                name = "ai_pinned"
                                value = false
                            }
                        }
                    }
                }
            }
            effect {
                keys = [size(ai_items), ai_busy, size(ai_done), ai_running, ai_error, scroll_max("ai")]
                if {
                    when = ai_pinned
                    scroll_to {
                        scroll = "ai"
                        offset = 100000
                    }
                }
            }

            # The picture. Wide: in the middle, between the two sides. Phone: across the top. It shows the video and
            # nothing else: a shot whose video is not on this device leaves it black.
            box {
                offset_x = max_width >= width_dp_expanded_lower_bound() ? 401 : 0
                width = max_width >= width_dp_expanded_lower_bound() ? (max_width - 402) / 2 : max_width
                height = max_width >= width_dp_expanded_lower_bound() ? max_height : min(max_width * 9 / 16, max_height * 0.4)
                background = "#000000"
                content_align = "center"
                video_engine {
                    fill_max_size = true
                }
            }

            # Phone only: the transport under the picture, then the switch between the two panels.
            if {
                when = max_width < width_dp_expanded_lower_bound()
                box {
                    offset_y = min(max_width * 9 / 16, max_height * 0.4)
                    width = max_width
                    height = 56
                    row {
                        fill_max_size = true
                        align = "center"
                        padding_horizontal = 8
                        icon_button {
                            icon = audio_engine_is_playing() ? "Pause" : "PlayArrow"
                            description = audio_engine_is_playing() ? "Pause" : "Play"
                            filled = true
                            on_click {
                                if {
                                    when = audio_engine_is_playing()
                                    call {
                                        name = "audio_engine.pause"
                                    }
                                    else {
                                        call {
                                            name = "audio_engine.play"
                                        }
                                    }
                                }
                            }
                        }
                        text {
                            value = "${floor(audio_engine_current_ms() / 60000)}:${pad(str(floor(audio_engine_current_ms() / 1000) % 60), 2)}.${floor(audio_engine_current_ms() % 1000 / 100)}"
                            style = "label_large"
                            font = "monospace"
                            color = "on_surface_variant"
                            padding_horizontal = 12
                        }
                        slider {
                            weight = 1
                            value = min(timeline_ms, audio_engine_current_ms())
                            min = 0
                            max = max(1, timeline_ms)
                            description = "Scrub the storyboard"
                            on_change {
                                set {
                                    name = "scrub_ms"
                                    value = it
                                }
                                run {
                                    steps = "scrub"
                                }
                            }
                        }
                    }
                }
                box {
                    offset_y = min(max_width * 9 / 16, max_height * 0.4) + 56
                    width = max_width
                    height = 48
                    padding_horizontal = 16
                    content_align = "center"
                    segmented_row {
                        fill_max_width = true
                        segmented_button {
                            label = "AI"
                            selected = panel == "ai"
                            on_click {
                                set {
                                    name = "panel"
                                    value = "ai"
                                }
                            }
                        }
                        segmented_button {
                            label = "Shots"
                            selected = panel == "shots"
                            on_click {
                                set {
                                    name = "panel"
                                    value = "shots"
                                }
                            }
                        }
                    }
                }
            }

            # The AI. Wide: the left side. Phone: one of the two panels under the picture. One left edge, 16, for the
            # header, the talk and the field. The user's message is a small bubble at the end side in the quieter text;
            # the AI's answer is the main text, drawn from its Markdown. A turn's own lines sit close, turns sit apart.
            # What the AI did is one quiet line that opens. The field is one line that grows, with send beside it, and
            # while the AI works send is Stop. The chats open in this same panel, in place of the talk.
            # Nothing here is needed to use the page: every change can be made by hand.
            if {
                when = max_width >= width_dp_expanded_lower_bound() || panel == "ai"
                column {
                    offset_y = max_width >= width_dp_expanded_lower_bound() ? 0 : min(max_width * 9 / 16, max_height * 0.4) + 104
                    width = max_width >= width_dp_expanded_lower_bound() ? 400 : max_width
                    height = max_width >= width_dp_expanded_lower_bound() ? max_height : max_height - min(max_width * 9 / 16, max_height * 0.4) - 104
                    background = "surface"
                    if {
                        when = ai_history_open
                        # The chats, newest first, in place of the talk: a tap opens one, its menu renames
                        # or deletes it, and back returns to the talk that was open.
                        row {
                            fill_max_width = true
                            height = 48
                            padding_start = 4
                            padding_end = 4
                            align = "center"
                            icon_button {
                                icon = "ArrowBack"
                                description = "Back to the chat"
                                content_color = "on_surface_variant"
                                on_click {
                                    set {
                                        name = "ai_history_open"
                                        value = false
                                    }
                                }
                            }
                            text {
                                weight = 1
                                value = "Chats"
                                style = "title_small"
                            }
                        }
                        divider {}
                        if {
                            when = size(ai_chats) == 0
                            box {
                                weight = 1
                                fill_max_width = true
                                padding = 24
                                content_align = "center"
                                text {
                                    value = "No chats yet."
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                    text_align = "center"
                                }
                            }
                            else {
                                column {
                                    weight = 1
                                    fill_max_width = true
                                    scroll_y = "ai_chats"
                                    padding_vertical = 8
                                    for {
                                        over = ai_chats
                                        as = "chat"
                                        # The chat that is open is the selected row.
                                        row {
                                            fill_max_width = true
                                            align = "center"
                                            background = chat.id == ai_session ? "secondary_container" : "surface"
                                            padding_start = 16
                                            padding_end = 4
                                            column {
                                                weight = 1
                                                padding_vertical = 10
                                                spaced_by = 2
                                                on_click {
                                                    set {
                                                        name = "ai_session"
                                                        value = chat.id
                                                    }
                                                    set {
                                                        name = "ai_error"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "ai_open"
                                                        value = -1
                                                    }
                                                    set {
                                                        name = "ai_last_open"
                                                        value = chat.id
                                                    }
                                                    set {
                                                        name = "ai_history_open"
                                                        value = false
                                                    }
                                                    run {
                                                        steps = "ai_load"
                                                    }
                                                }
                                                text {
                                                    value = chat.title != "" ? chat.title : chat.first
                                                    style = "body_large"
                                                    color = "on_surface"
                                                    max_lines = 1
                                                }
                                                text {
                                                    value = day(chat.updated) == "Today" ? "Today" : (day(chat.updated) == "Yesterday" ? "Yesterday" : day_month(chat.updated))
                                                    style = "body_small"
                                                    color = "on_surface_variant"
                                                }
                                            }
                                            box {
                                                icon_button {
                                                    icon = "MoreVert"
                                                    description = "More for ${chat.title != "" ? chat.title : chat.first}"
                                                    content_color = "on_surface_variant"
                                                    on_click {
                                                        set {
                                                            name = "ai_chat_menu"
                                                            value = chat.id
                                                        }
                                                    }
                                                }
                                                menu {
                                                    expanded = ai_chat_menu == chat.id
                                                    on_dismiss {
                                                        set {
                                                            name = "ai_chat_menu"
                                                            value = ""
                                                        }
                                                    }
                                                    item {
                                                        label = "Rename"
                                                        on_click {
                                                            set {
                                                                name = "ai_chat_menu"
                                                                value = ""
                                                            }
                                                            set {
                                                                name = "ai_rename_text"
                                                                value = chat.title != "" ? chat.title : chat.first
                                                            }
                                                            set {
                                                                name = "ai_rename"
                                                                value = chat.id
                                                            }
                                                        }
                                                    }
                                                    item {
                                                        label = "Delete"
                                                        on_click {
                                                            set {
                                                                name = "ai_chat_menu"
                                                                value = ""
                                                            }
                                                            set {
                                                                name = "ai_delete_name"
                                                                value = chat.title != "" ? chat.title : chat.first
                                                            }
                                                            set {
                                                                name = "ai_delete"
                                                                value = chat.id
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        else {
                            # The header: the open chat's name ("New chat" while the panel is empty; what was said first
                            # while the model has not named it), the earlier chats, and a new chat. The two
                            # controls are drawn quieter than the name.
                            row {
                                fill_max_width = true
                                height = 48
                                padding_start = 16
                                padding_end = 4
                                align = "center"
                                text {
                                    weight = 1
                                    value = ai_session == "" ? "New chat" : (ai_title != "" ? ai_title : ai_first)
                                    style = "title_small"
                                    max_lines = 1
                                }
                                icon_button {
                                    icon = "History"
                                    description = "Chat history"
                                    content_color = "on_surface_variant"
                                    enabled = !ai_busy
                                    on_click {
                                        run {
                                            steps = "ai_history"
                                        }
                                        set {
                                            name = "ai_history_open"
                                            value = true
                                        }
                                    }
                                }
                                # A new chat: the panel is emptied. The chat that was open is kept; nothing new exists until
                                # a first message is sent.
                                icon_button {
                                    icon = "Add"
                                    description = "New chat"
                                    content_color = "on_surface_variant"
                                    enabled = ai_session != "" && !ai_busy
                                    on_click {
                                        set {
                                            name = "ai_session"
                                            value = ""
                                        }
                                        set {
                                            name = "ai_error"
                                            value = ""
                                        }
                                        set {
                                            name = "ai_open"
                                            value = -1
                                        }
                                        set {
                                            name = "ai_last_open"
                                            value = ""
                                        }
                                        run {
                                            steps = "ai_load"
                                        }
                                    }
                                }
                            }
                            divider {}
                            if {
                                when = size(ai_items) == 0 && !ai_busy && ai_error == ""
                                # Nothing said yet: one line in the middle of the empty space says what to do.
                                box {
                                    weight = 1
                                    fill_max_width = true
                                    padding = 24
                                    content_align = "center"
                                    text {
                                        value = "Ask for a change to this storyboard, or make it by hand."
                                        style = "body_medium"
                                        color = "on_surface_variant"
                                        text_align = "center"
                                    }
                                }
                                else {
                                    box {
                                        weight = 1
                                        fill_max_width = true
                                        content_align = "bottom_center"
                                        column {
                                            fill_max_size = true
                                            scroll_y = "ai"
                                            padding_horizontal = 16
                                            padding_vertical = 12
                                            spaced_by = 8
                                            for {
                                                over = range(0, size(ai_items))
                                                as = "at"
                                                if {
                                                    when = ai_items[at].kind == "you"
                                                    # A turn starts with the user's message: it sits apart from the turn before.
                                                    box {
                                                        fill_max_width = true
                                                        padding_start = 48
                                                        padding_top = at == 0 ? 0 : 16
                                                        content_align = "center_end"
                                                        text {
                                                            value = ai_items[at].text
                                                            style = "body_medium"
                                                            color = "on_surface_variant"
                                                            shape = "rounded:16"
                                                            background = "surface_container_high"
                                                            padding_horizontal = 12
                                                            padding_vertical = 8
                                                        }
                                                    }
                                                }
                                                if {
                                                    when = ai_items[at].kind == "ai"
                                                    markdown {
                                                        fill_max_width = true
                                                        content = ai_items[at].text
                                                        retain_state = true
                                                        immediate = true
                                                        colors {
                                                            text = "on_surface"
                                                        }
                                                        typography {
                                                            h1 = "title_large"
                                                            h2 = "title_medium"
                                                            h3 = "title_small"
                                                            h4 = "title_small"
                                                            h5 = "title_small"
                                                            h6 = "title_small"
                                                            text = "body_medium"
                                                            paragraph = "body_medium"
                                                            ordered = "body_medium"
                                                            bullet = "body_medium"
                                                            list = "body_medium"
                                                            quote = "body_medium"
                                                        }
                                                    }
                                                    # Under an answer: its words are copied with one press, and Undo puts the
                                                    # storyboard and the files the AI changed back to how they were before the
                                                    # message this answers.
                                                    row {
                                                        align = "center"
                                                        icon_button {
                                                            icon = ai_copied == at ? "Check" : "ContentCopy"
                                                            description = ai_copied == at ? "Copied" : "Copy answer"
                                                            content_color = "on_surface_variant"
                                                            on_click {
                                                                call {
                                                                    name = "clipboard.copy"
                                                                    text = ai_items[at].text
                                                                }
                                                                set {
                                                                    name = "ai_copied"
                                                                    value = at
                                                                }
                                                                launch {
                                                                    name = "stories_ai_copied"
                                                                    steps = "ai_copied_done"
                                                                }
                                                            }
                                                        }
                                                        if {
                                                            when = ai_items[at].undo
                                                            text_button {
                                                                label = "Undo"
                                                                enabled = !ai_busy
                                                                on_click {
                                                                    set {
                                                                        name = "ai_undo_text"
                                                                        value = ai_items[at].asked
                                                                    }
                                                                    set {
                                                                        name = "ai_undo"
                                                                        value = ai_items[at].message
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                if {
                                                    when = ai_items[at].kind == "steps"
                                                    column {
                                                        spaced_by = 4
                                                        row {
                                                            height = 48
                                                            align = "center"
                                                            spaced_by = 6
                                                            on_click {
                                                                set {
                                                                    name = "ai_open"
                                                                    value = ai_open == at ? -1 : at
                                                                }
                                                            }
                                                            icon {
                                                                name = ai_items[at].failed > 0 ? "Close" : "Check"
                                                                size = 14
                                                                tint = "on_surface_variant"
                                                            }
                                                            text {
                                                                value = "${ai_items[at].count} ${ai_items[at].count == 1 ? "step" : "steps"}${ai_items[at].failed > 0 ? " · ${ai_items[at].failed} failed" : ""}"
                                                                style = "label_medium"
                                                                color = "on_surface_variant"
                                                            }
                                                            icon {
                                                                name = ai_open == at ? "ExpandLess" : "ExpandMore"
                                                                description = ai_open == at ? "Hide the steps" : "Show the steps"
                                                                size = 16
                                                                tint = "on_surface_variant"
                                                            }
                                                        }
                                                        if {
                                                            when = ai_open == at
                                                            for {
                                                                over = ai_items[at].steps
                                                                as = "done"
                                                                text {
                                                                    value = done
                                                                    style = "label_small"
                                                                    color = "on_surface_variant"
                                                                    padding_start = 20
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            # The request under way: it is drawn from the page until it ends and the talk is read
                                            # from the device again, where it is kept whether it was answered or not.
                                            if {
                                                when = ai_busy
                                                box {
                                                    fill_max_width = true
                                                    padding_start = 48
                                                    padding_top = size(ai_items) == 0 ? 0 : 16
                                                    content_align = "center_end"
                                                    text {
                                                        value = ai_sent
                                                        style = "body_medium"
                                                        color = "on_surface_variant"
                                                        shape = "rounded:16"
                                                        background = "surface_container_high"
                                                        padding_horizontal = 12
                                                        padding_vertical = 8
                                                    }
                                                }
                                            }
                                            # The answer as it is being written.
                                            if {
                                                when = ai_busy && ai_streaming
                                                markdown {
                                                    fill_max_width = true
                                                    chunks = ai_chunks
                                                    colors {
                                                        text = "on_surface"
                                                    }
                                                    typography {
                                                        h1 = "title_large"
                                                        h2 = "title_medium"
                                                        h3 = "title_small"
                                                        h4 = "title_small"
                                                        h5 = "title_small"
                                                        h6 = "title_small"
                                                        text = "body_medium"
                                                        paragraph = "body_medium"
                                                        ordered = "body_medium"
                                                        bullet = "body_medium"
                                                        list = "body_medium"
                                                        quote = "body_medium"
                                                    }
                                                }
                                            }
                                            # While the AI works: each step it has done, named as it ends, then the step running now by
                                            # its name, or "Working…" while the model decides the next one.
                                            if {
                                                when = ai_busy
                                                column {
                                                    spaced_by = 4
                                                    for {
                                                        over = ai_done
                                                        as = "done"
                                                        row {
                                                            align = "center"
                                                            spaced_by = 6
                                                            icon {
                                                                name = done == "A step failed" ? "Close" : "Check"
                                                                size = 14
                                                                tint = "on_surface_variant"
                                                            }
                                                            text {
                                                                value = done
                                                                style = "label_medium"
                                                                color = "on_surface_variant"
                                                            }
                                                        }
                                                    }
                                                    row {
                                                        align = "center"
                                                        spaced_by = 6
                                                        spinner {
                                                            size = 14
                                                            stroke = 2
                                                        }
                                                        text {
                                                            value = ai_running == "" ? "Working…" : get(ai_step_running, ai_running)
                                                            style = "label_medium"
                                                            color = "on_surface_variant"
                                                        }
                                                    }
                                                }
                                            }
                                            # A request that failed: one plain sentence, and the same request again right under it.
                                            if {
                                                when = ai_error != "" && !ai_busy
                                                column {
                                                    text {
                                                        value = "That did not go through. Try again."
                                                        style = "body_medium"
                                                        color = "error"
                                                    }
                                                    row {
                                                        text_button {
                                                            label = "Retry"
                                                            on_click {
                                                                launch {
                                                                    name = "stories_ai"
                                                                    steps = "ai_send"
                                                                }
                                                            }
                                                        }
                                                        if {
                                                            when = ai_failed_point
                                                            text_button {
                                                                label = "Undo"
                                                                on_click {
                                                                    set {
                                                                        name = "ai_undo_text"
                                                                        value = ai_sent
                                                                    }
                                                                    set {
                                                                        name = "ai_undo"
                                                                        value = ai_users + 1
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        # The reader has scrolled up: one press goes back to the newest line.
                                        if {
                                            when = !ai_pinned
                                            box {
                                                padding_bottom = 8
                                                surface {
                                                    shape = "rounded:24"
                                                    color = "surface_container_high"
                                                    shadow = 2
                                                    icon_button {
                                                        icon = "ArrowDownward"
                                                        description = "Jump to latest"
                                                        on_click {
                                                            set {
                                                                name = "ai_pinned"
                                                                value = true
                                                            }
                                                            scroll_to {
                                                                scroll = "ai"
                                                                offset = 100000
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            # What a command answered, as one line above the field.
                            if {
                                when = ai_note != ""
                                text {
                                    fill_max_width = true
                                    padding_horizontal = 20
                                    padding_top = 8
                                    value = ai_note
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                }
                            }
                            # The field: one line that grows to six, with send beside it. While the AI works, send is Stop.
                            box {
                                fill_max_width = true
                                padding_horizontal = 16
                                padding_top = 8
                                padding_bottom = 12
                                surface {
                                    fill_max_width = true
                                    shape = "rounded:28"
                                    color = "surface"
                                    border = 1
                                    border_color = "outline_variant"
                                    row {
                                        fill_max_width = true
                                        align = "bottom"
                                        padding_start = 4
                                        padding_end = 4
                                        text_field {
                                            weight = 1
                                            filled = true
                                            bare = true
                                            value = ai_text
                                            placeholder = "Ask for a change"
                                            max_lines = 6
                                            on_change {
                                                set {
                                                    name = "ai_text"
                                                    value = it
                                                }
                                            }
                                            on_submit {
                                                run {
                                                    steps = "ai_ask"
                                                }
                                            }
                                            # Enter sends, as a chat's message box does; with Shift it starts a new line.
                                            on_preview_key_event {
                                                return = type(it) == "KeyDown" && (key(it) == "Enter" || key(it) == "NumPadEnter") && !is_shift_pressed(it)
                                                if {
                                                    when = !ai_busy && !blank(ai_text)
                                                    run {
                                                        steps = "ai_ask"
                                                    }
                                                }
                                            }
                                        }
                                        box {
                                            padding_bottom = 4
                                            if {
                                                when = ai_busy
                                                # Stop: the request is ended where it is, and the talk shown as the device holds it.
                                                icon_button {
                                                    icon = "Stop"
                                                    description = "Stop the AI"
                                                    filled = true
                                                    on_click {
                                                        cancel {
                                                            name = "stories_ai"
                                                        }
                                                        cancel {
                                                            name = "stories_ai_title"
                                                        }
                                                        set {
                                                            name = "ai_busy"
                                                            value = false
                                                        }
                                                        run {
                                                            steps = "ai_load"
                                                        }
                                                    }
                                                }
                                                else {
                                                    icon_button {
                                                        icon = "ArrowUpward"
                                                        description = "Send to the AI"
                                                        filled = true
                                                        enabled = !blank(ai_text)
                                                        on_click {
                                                            run {
                                                                steps = "ai_ask"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = max_width >= width_dp_expanded_lower_bound()
                box {
                    offset_x = 400
                    width = 1
                    height = max_height
                    background = "outline_variant"
                }
                box {
                    offset_x = 401 + (max_width - 402) / 2
                    width = 1
                    height = max_height
                    background = "outline_variant"
                }
            }

            # The scenes, one under another, each with what was picked for it and its shots. Wide: the right side.
            # Phone: the other panel.
            if {
                when = max_width >= width_dp_expanded_lower_bound() || panel == "shots"
                box {
                    offset_x = max_width >= width_dp_expanded_lower_bound() ? 402 + (max_width - 402) / 2 : 0
                    offset_y = max_width >= width_dp_expanded_lower_bound() ? 0 : min(max_width * 9 / 16, max_height * 0.4) + 104
                    width = max_width >= width_dp_expanded_lower_bound() ? (max_width - 402) / 2 : max_width
                    height = max_width >= width_dp_expanded_lower_bound() ? max_height : max_height - min(max_width * 9 / 16, max_height * 0.4) - 104
                    background = "surface"
                    column {
                        fill_max_size = true
                        scroll = "vertical"
                        padding_vertical = 12
                        spaced_by = 24
                        if {
                            when = storyboard_row == 0
                            text {
                                value = "No storyboard yet. Storyboards, at the top, is where one is made."
                                style = "body_medium"
                                color = "on_surface_variant"
                                padding_horizontal = 16
                            }
                        }
                        for {
                            over = range(0, size(scenes))
                            as = "sc"
                            column {
                                fill_max_width = true
                                spaced_by = 10
                                row {
                                    fill_max_width = true
                                    padding_horizontal = 16
                                    align = "center"
                                    spaced_by = 8
                                    box {
                                        size = 10
                                        shape = "circle"
                                        background = scenes[sc].color
                                    }
                                    text {
                                        weight = 1
                                        value = "Scene ${sc + 1}"
                                        style = "title_medium"
                                    }
                                }
                                # The scene's place, air and light, each picked from its list: a tap opens the list. One
                                # not picked yet shows the list's name.
                                flow_row {
                                    fill_max_width = true
                                    padding_horizontal = 16
                                    spaced_by = 6
                                    vertical_spaced_by = 6
                                    for {
                                        over = scene_fields
                                        as = "field"
                                        box {
                                            text {
                                                value = get(scenes[sc], field) == "" ? get(scene_field_names, field) : get(scenes[sc], field)
                                                style = "label_medium"
                                                color = get(scenes[sc], field) == "" ? "on_surface_variant" : "on_surface"
                                                shape = "rounded:6"
                                                border = 1
                                                border_color = "outline_variant"
                                                padding_horizontal = 8
                                                padding_vertical = 4
                                                on_click {
                                                    set {
                                                        name = "menu_open"
                                                        value = "scene${sc}.${field}"
                                                    }
                                                }
                                            }
                                            menu {
                                                expanded = menu_open == "scene${sc}.${field}"
                                                on_dismiss {
                                                    set {
                                                        name = "menu_open"
                                                        value = ""
                                                    }
                                                }
                                                for {
                                                    over = get(options, field)
                                                    as = "option"
                                                    item {
                                                        label = option
                                                        on_click {
                                                            set {
                                                                name = "scenes"
                                                                value = set_at(scenes, sc, put(scenes[sc], field, option))
                                                            }
                                                            set {
                                                                name = "menu_open"
                                                                value = ""
                                                            }
                                                            call {
                                                                name = "table.write"
                                                                table = "stories.storyboard"
                                                                at = (storyboard_row - 1) * 508144 + 80 + sc * 15736 + get(scene_field_places, field)
                                                                body = bytes_put_number(bytes_new(1), 0, 1, index_of(get(options, field), option) + 1)
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "stories.queue"
                                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/scenes/${sc}/${get(scene_field_paths, field)}?value=${index_of(get(options, field), option) + 1}" })
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if {
                                    when = size(scenes[sc].shots) == 0
                                    text {
                                        value = "No shots yet."
                                        style = "body_medium"
                                        color = "on_surface_variant"
                                        padding_horizontal = 16
                                    }
                                }
                                # The scene's shots, side by side: each with its picture when it has one, when it runs on
                                # the reel, its values picked from lists, what it shows in the author's words, and how it
                                # joins the shot after it.
                                row {
                                    fill_max_width = true
                                    scroll = "horizontal"
                                    padding_horizontal = 16
                                    spaced_by = 12
                                    for {
                                        over = scenes[sc].shots
                                        as = "si"
                                        surface {
                                            width = 220
                                            shape = "medium"
                                            color = "surface_container_high"
                                            border = shots[si].slot >= 0 && shots[si].slot == current_slot ? 2 : 0
                                            border_color = "primary"
                                            column {
                                                fill_max_width = true
                                                # The still is drawn from its file on this device.
                                                if {
                                                    when = has(pictures, shots[si].still)
                                                    image {
                                                        fill_max_width = true
                                                        aspect_ratio = 1.92
                                                        url = get(pictures, shots[si].still)
                                                        description = "Shot ${si + 1}, its picture"
                                                        content_scale = "crop"
                                                    }
                                                }
                                                box {
                                                    fill_max_width = true
                                                    height = 4
                                                    background = scenes[sc].color
                                                }
                                                column {
                                                    fill_max_width = true
                                                    padding = 12
                                                    spaced_by = 8
                                                    text {
                                                        value = "Shot ${si + 1}"
                                                        style = "label_medium"
                                                        color = "primary"
                                                    }
                                                    text {
                                                        value = shots[si].slot < 0 ? "Not on the reel" : "${floor(slots[shots[si].slot].start_ms / 60000)}:${pad(str(floor(slots[shots[si].slot].start_ms / 1000) % 60), 2)} to ${floor(slots[shots[si].slot].end_ms / 60000)}:${pad(str(floor(slots[shots[si].slot].end_ms / 1000) % 60), 2)}"
                                                        style = "label_small"
                                                        color = "on_surface_variant"
                                                    }
                                                    # Each value is picked from its list: a tap opens the list. One not picked yet shows the
                                                    # list's name.
                                                    flow_row {
                                                        fill_max_width = true
                                                        spaced_by = 6
                                                        vertical_spaced_by = 6
                                                        for {
                                                            over = fields
                                                            as = "field"
                                                            box {
                                                                text {
                                                                    value = get(shots[si], field) == "" ? get(shot_field_names, field) : get(shots[si], field)
                                                                    style = "label_medium"
                                                                    color = get(shots[si], field) == "" ? "on_surface_variant" : "on_surface"
                                                                    shape = "rounded:6"
                                                                    background = "surface_container_highest"
                                                                    padding_horizontal = 8
                                                                    padding_vertical = 4
                                                                    on_click {
                                                                        set {
                                                                            name = "menu_open"
                                                                            value = "${si}.${field}"
                                                                        }
                                                                    }
                                                                }
                                                                menu {
                                                                    expanded = menu_open == "${si}.${field}"
                                                                    on_dismiss {
                                                                        set {
                                                                            name = "menu_open"
                                                                            value = ""
                                                                        }
                                                                    }
                                                                    for {
                                                                        over = get(options, field)
                                                                        as = "option"
                                                                        item {
                                                                            label = option
                                                                            on_click {
                                                                                set {
                                                                                    name = "shots"
                                                                                    value = set_at(shots, si, put(shots[si], field, option))
                                                                                }
                                                                                set {
                                                                                    name = "menu_open"
                                                                                    value = ""
                                                                                }
                                                                                call {
                                                                                    name = "table.write"
                                                                                    table = "stories.storyboard"
                                                                                    at = (storyboard_row - 1) * 508144 + 251856 + si * 224 + get(shot_field_places, field)
                                                                                    body = bytes_put_number(bytes_new(1), 0, 1, index_of(get(options, field), option) + 1)
                                                                                }
                                                                                call {
                                                                                    name = "table.append"
                                                                                    table = "stories.queue"
                                                                                    body = record("queued", { method = "PATCH", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/shots/${si}/${field}?value=${index_of(get(options, field), option) + 1}" })
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    # What the shot shows, in the author's words: what is typed is sent at once.
                                                    text_field {
                                                        fill_max_width = true
                                                        value = shots[si].note
                                                        filled = true
                                                        bare = true
                                                        placeholder = "What the shot shows"
                                                        font_size = 12
                                                        line_height = 16
                                                        on_change {
                                                            set {
                                                                name = "shots"
                                                                value = set_at(shots, si, put(shots[si], "note", replace(it, "\n", " ")))
                                                            }
                                                            call {
                                                                name = "table.write"
                                                                table = "stories.storyboard"
                                                                at = (storyboard_row - 1) * 508144 + 251856 + si * 224 + 96
                                                                body = bytes_put_text(bytes_new(128), 0, shots[si].note)
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "stories.queue"
                                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/shots/${si}/override_intent?value=${url_encode(shots[si].note)}" })
                                                            }
                                                        }
                                                    }
                                                    # How it joins the shot placed after it on the reel, picked from its list.
                                                    if {
                                                        when = shots[si].next >= 0
                                                        row {
                                                            align = "center"
                                                            spaced_by = 6
                                                            text {
                                                                value = "Cut to Shot ${shots[si].next + 1}"
                                                                style = "label_small"
                                                                color = "on_surface_variant"
                                                            }
                                                            box {
                                                                text {
                                                                    value = shots[si].cut == "" ? "Cut" : shots[si].cut
                                                                    style = "label_medium"
                                                                    color = shots[si].cut == "" ? "on_surface_variant" : "on_surface"
                                                                    shape = "rounded:6"
                                                                    background = "surface_container_highest"
                                                                    padding_horizontal = 8
                                                                    padding_vertical = 4
                                                                    on_click {
                                                                        set {
                                                                            name = "menu_open"
                                                                            value = "${si}.cut"
                                                                        }
                                                                    }
                                                                }
                                                                menu {
                                                                    expanded = menu_open == "${si}.cut"
                                                                    on_dismiss {
                                                                        set {
                                                                            name = "menu_open"
                                                                            value = ""
                                                                        }
                                                                    }
                                                                    for {
                                                                        over = options.cut
                                                                        as = "option"
                                                                        item {
                                                                            label = option
                                                                            on_click {
                                                                                set {
                                                                                    name = "shots"
                                                                                    value = set_at(shots, si, put(shots[si], "cut", option))
                                                                                }
                                                                                set {
                                                                                    name = "menu_open"
                                                                                    value = ""
                                                                                }
                                                                                # The cut between the two shots gets the value; with none yet, a new cut is written after the last.
                                                                                set {
                                                                                    name = "found"
                                                                                    value = -1
                                                                                }
                                                                                for {
                                                                                    over = range(0, size(cut_rows))
                                                                                    as = "ct"
                                                                                    if {
                                                                                        when = cut_rows[ct].from == shots[si].id && cut_rows[ct].to == shots[shots[si].next].id
                                                                                        set {
                                                                                            name = "found"
                                                                                            value = ct
                                                                                        }
                                                                                    }
                                                                                }
                                                                                if {
                                                                                    when = found >= 0
                                                                                    call {
                                                                                        name = "table.write"
                                                                                        table = "stories.storyboard"
                                                                                        at = (storyboard_row - 1) * 508144 + 500048 + found * 40 + 36
                                                                                        body = bytes_put_number(bytes_new(1), 0, 1, index_of(options.cut, option) + 1)
                                                                                    }
                                                                                    else {
                                                                                        if {
                                                                                            when = size(cut_rows) < 128
                                                                                            call {
                                                                                                name = "table.write"
                                                                                                table = "stories.storyboard"
                                                                                                at = (storyboard_row - 1) * 508144 + 500048 + size(cut_rows) * 40
                                                                                                body = record("cut", { from = shots[si].id, to = shots[shots[si].next].id, operator = index_of(options.cut, option) + 1 })
                                                                                            }
                                                                                            call {
                                                                                                name = "table.write"
                                                                                                table = "stories.storyboard"
                                                                                                at = (storyboard_row - 1) * 508144 + 508124
                                                                                                body = bytes_put_number(bytes_new(4), 0, 4, size(cut_rows) + 1)
                                                                                            }
                                                                                            call {
                                                                                                name = "table.write"
                                                                                                table = "stories.storyboard"
                                                                                                at = (storyboard_row - 1) * 508144 + 24
                                                                                                body = bytes_put_number(bytes_new(4), 0, 4, size(cut_rows) + 1)
                                                                                            }
                                                                                            else {
                                                                                                snackbar {
                                                                                                    text = "This storyboard has no room for another cut."
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                                call {
                                                                                    name = "table.append"
                                                                                    table = "stories.queue"
                                                                                    body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/cuts?from=${si}&to=${shots[si].next}&operator=${index_of(options.cut, option) + 1}" })
                                                                                }
                                                                                call {
                                                                                    name = "table.read"
                                                                                    table = "stories.storyboard"
                                                                                    at = (storyboard_row - 1) * 508144
                                                                                    count = 64
                                                                                    as = "storyboard"
                                                                                    into = "head_rows"
                                                                                }
                                                                                call {
                                                                                    name = "table.read"
                                                                                    table = "stories.storyboard"
                                                                                    at = (storyboard_row - 1) * 508144 + 500048
                                                                                    count = head_rows[0].cuts * 40
                                                                                    as = "cut"
                                                                                    into = "cut_rows"
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                # A new shot of the scene: it is written into the device's table with a new id, then put on the
                                # reel after the last slot. Both are queued.
                                text_button {
                                    icon = "Add"
                                    label = "Add shot"
                                    description = "Add a shot to Scene ${sc + 1}"
                                    margin_start = 4
                                    on_click {
                                        if {
                                            when = size(shots) < 128 && size(slots) < 512
                                            set {
                                                name = "new_id"
                                                value = uuid()
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 251856 + size(shots) * 224
                                                body = record("shot", { id = new_id, scene_id = scene_rows[sc].id })
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 508120
                                                body = bytes_put_number(bytes_new(4), 0, 4, size(shots) + 1)
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 20
                                                body = bytes_put_number(bytes_new(4), 0, 4, size(shots) + 1)
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 280528 + size(slots) * 40
                                                body = record("slot", { start_ms = size(slots) == 0 ? 0 : slots[size(slots) - 1].end_ms, duration_ms = new_slot_ms, shot_id = new_id })
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 508128
                                                body = bytes_put_number(bytes_new(4), 0, 4, size(slots) + 1)
                                            }
                                            call {
                                                name = "table.write"
                                                table = "stories.storyboard"
                                                at = (storyboard_row - 1) * 508144 + 28
                                                body = bytes_put_number(bytes_new(4), 0, 4, size(slots) + 1)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "stories.queue"
                                                body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/shots?id=${new_id}&scene=${sc}" })
                                            }
                                            call {
                                                name = "table.append"
                                                table = "stories.queue"
                                                body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/reel?index=${size(slots)}&shot=${size(shots)}&reel_start_ms=${size(slots) == 0 ? 0 : slots[size(slots) - 1].end_ms}&duration_ms=${new_slot_ms}" })
                                            }
                                            run {
                                                steps = "read_board"
                                            }
                                            else {
                                                snackbar {
                                                    text = "This storyboard has no room for another shot."
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if {
                            when = storyboard_row > 0
                            text_button {
                                icon = "Add"
                                label = "Add scene"
                                margin_start = 4
                                on_click {
                                    # A new scene: written into the device's table with a new id, after the last, and queued.
                                    if {
                                        when = size(scenes) < 16
                                        set {
                                            name = "new_id"
                                            value = uuid()
                                        }
                                        call {
                                            name = "table.write"
                                            table = "stories.storyboard"
                                            at = (storyboard_row - 1) * 508144 + 80 + size(scenes) * 15736
                                            body = record("scene", { id = new_id })
                                        }
                                        call {
                                            name = "table.write"
                                            table = "stories.storyboard"
                                            at = (storyboard_row - 1) * 508144 + 508116
                                            body = bytes_put_number(bytes_new(4), 0, 4, size(scenes) + 1)
                                        }
                                        call {
                                            name = "table.write"
                                            table = "stories.storyboard"
                                            at = (storyboard_row - 1) * 508144 + 16
                                            body = bytes_put_number(bytes_new(4), 0, 4, size(scenes) + 1)
                                        }
                                        call {
                                            name = "table.append"
                                            table = "stories.queue"
                                            body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards/${storyboard_id}/scenes?id=${new_id}" })
                                        }
                                        run {
                                            steps = "read_board"
                                        }
                                        else {
                                            snackbar {
                                                text = "This storyboard has no room for another scene."
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        # A chat is renamed: the name typed is kept in the chat's own table.
        dialog {
            visible = ai_rename != ""
            on_dismiss {
                set {
                    name = "ai_rename"
                    value = ""
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = "Rename chat"
                        style = "headline_small"
                    }
                    text_field {
                        fill_max_width = true
                        value = ai_rename_text
                        label = "Name"
                        single_line = true
                        on_change {
                            set {
                                name = "ai_rename_text"
                                value = it
                            }
                        }
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = "Cancel"
                                on_click {
                                    set {
                                        name = "ai_rename"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                            text_button {
                                label = "Save"
                                enabled = !blank(ai_rename_text)
                                on_click {
                                    call {
                                        name = "table.write"
                                        table = "stories.chat_head.${ai_rename}"
                                        as = "chat_head"
                                        row = 1
                                        set = { title = ai_rename_text }
                                    }
                                    if {
                                        when = ai_rename == ai_session
                                        set {
                                            name = "ai_title"
                                            value = ai_rename_text
                                        }
                                    }
                                    set {
                                        name = "ai_rename"
                                        value = ""
                                    }
                                    run {
                                        steps = "ai_history"
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        # Undo is asked first: it removes every change made after that message, by hand or by the AI, and the talk
        # from that message on.
        dialog {
            visible = ai_undo > 0
            on_dismiss {
                set {
                    name = "ai_undo"
                    value = 0
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = "Undo this change?"
                        style = "headline_small"
                    }
                    text {
                        value = "The storyboard and every file the AI changed go back to how they were before “${ai_undo_text}”. Every change made after it is removed."
                        style = "body_medium"
                        color = "on_surface_variant"
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = "Cancel"
                                on_click {
                                    set {
                                        name = "ai_undo"
                                        value = 0
                                    }
                                }
                            }
                            text_button {
                                label = "Undo"
                                on_click {
                                    run {
                                        steps = "ai_restore"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        # A chat is deleted only after it is asked: its table is removed from this device, and it cannot be brought back.
        dialog {
            visible = ai_delete != ""
            on_dismiss {
                set {
                    name = "ai_delete"
                    value = ""
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = "Delete this chat?"
                        style = "headline_small"
                    }
                    text {
                        value = "“${ai_delete_name}” is removed from this device and cannot be brought back."
                        style = "body_medium"
                        color = "on_surface_variant"
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = "Cancel"
                                on_click {
                                    set {
                                        name = "ai_delete"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                            text_button {
                                label = "Delete"
                                on_click {
                                    # The chat's checkpoints go with it, each with the files it keeps: one for each of its
                                    # messages, and one more a request that failed may have left.
                                    call {
                                        name = "koog.chat_history_provider.load"
                                        table = "stories.messages.${ai_delete}"
                                        conversation_id = ai_delete
                                        into = "ai_gone"
                                    }
                                    set {
                                        name = "ai_gone_users"
                                        value = 0
                                    }
                                    for {
                                        over = ai_gone
                                        as = "gone"
                                        if {
                                            when = role(gone) == "User"
                                            set {
                                                name = "ai_gone_users"
                                                value = ai_gone_users + 1
                                            }
                                        }
                                    }
                                    for {
                                        over = range(1, ai_gone_users + 2)
                                        as = "n"
                                        set {
                                            name = "ai_point_head"
                                            value = "stories.checkpoint.${ai_delete}.${n}"
                                        }
                                        call {
                                            name = "file.size"
                                            file = ai_point_head
                                            into = "ai_point_size"
                                        }
                                        if {
                                            when = ai_point_size > 0
                                            call {
                                                name = "file.read"
                                                file = ai_point_head
                                                at = 0
                                                count = ai_point_size
                                                into = "ai_point_bytes"
                                            }
                                            for {
                                                over = range(1, size(split(ai_point_bytes, "\n")))
                                                as = "k"
                                                call {
                                                    name = "file.delete"
                                                    file = "${ai_point_head}.${k}"
                                                }
                                            }
                                            call {
                                                name = "file.delete"
                                                file = ai_point_head
                                            }
                                        }
                                        call {
                                            name = "file.delete"
                                            file = "${ai_point_head}.row"
                                        }
                                    }
                                    set {
                                        name = "ai_point_bytes"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_gone"
                                        value = []
                                    }
                                    call {
                                        name = "table.delete"
                                        table = "stories.messages.${ai_delete}"
                                    }
                                    call {
                                        name = "table.delete"
                                        table = "stories.chat_head.${ai_delete}"
                                    }
                                    if {
                                        when = ai_delete == ai_session
                                        set {
                                            name = "ai_session"
                                            value = ""
                                        }
                                        set {
                                            name = "ai_last_open"
                                            value = ""
                                        }
                                        run {
                                            steps = "ai_load"
                                        }
                                    }
                                    set {
                                        name = "ai_delete"
                                        value = ""
                                    }
                                    run {
                                        steps = "ai_history"
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        # The storyboards: pick the one the studio works on, or make a new one.
        dialog {
            visible = storyboards_open
            on_dismiss {
                set {
                    name = "storyboards_open"
                    value = false
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 8
                    text {
                        value = "Storyboards"
                        style = "headline_small"
                    }
                    if {
                        when = size(storyboard_rows) == 0
                        text {
                            value = "None yet."
                            style = "body_medium"
                            color = "on_surface_variant"
                        }
                    }
                    for {
                        over = range(0, size(storyboard_rows))
                        as = "sb"
                        row {
                            fill_max_width = true
                            align = "center"
                            padding_vertical = 8
                            on_click {
                                set {
                                    name = "storyboard_row"
                                    value = sb + 1
                                }
                                set {
                                    name = "storyboards_open"
                                    value = false
                                }
                                run {
                                    steps = "open_storyboard"
                                }
                            }
                            column {
                                weight = 1
                                text {
                                    value = "${storyboard_rows[sb].scenes} scenes · ${storyboard_rows[sb].shots} shots · ${storyboard_rows[sb].reel} on the reel"
                                    style = "body_large"
                                    color = sb + 1 == storyboard_row ? "primary" : "on_surface"
                                }
                            }
                        }
                    }
                    text_button {
                        icon = "Add"
                        label = "New storyboard"
                        on_click {
                            # A new storyboard: an empty row with a new id, after the last row of the device's table. The queued change
                            # points at the row, so the whole storyboard is what is sent.
                            set {
                                name = "new_id"
                                value = uuid()
                            }
                            call {
                                name = "table.size"
                                table = "stories.storyboard"
                                into = "kept_size"
                            }
                            call {
                                name = "table.append"
                                table = "stories.storyboard"
                                body = bytes_join([record("storyboard", { id = new_id }), record("node", { id = new_id }), bytes_new(508064)])
                            }
                            call {
                                name = "table.append"
                                table = "stories.queue"
                                body = record("queued", { method = "POST", url = "${api_url()}/api/stories/storyboards", table = "stories.storyboard", row = floor(kept_size / 508144), row_size = 508144 })
                            }
                            set {
                                name = "storyboard_row"
                                value = 0
                            }
                            run {
                                steps = "fetch"
                            }
                            set {
                                name = "storyboards_open"
                                value = false
                            }
                            run {
                                steps = "open_storyboard"
                            }
                        }
                    }
                }
            }
        }
    }
}
