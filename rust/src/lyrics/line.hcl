screen "lyrics/line" {
    # A step forward from the writing or the list, and back: Material's shared axis X, a 30 dp slide with a fade.
    transition {
        motion_scheme = "expressive"
        slide_animation_spec = "default_spatial_spec"
        fade_animation_spec = "default_effects_spec"
        enter = ["slide_in_from_end", "fade_in"]
        exit = ["slide_out_to_start", "fade_out"]
        pop_enter = ["slide_in_from_start", "fade_in"]
        pop_exit = ["slide_out_to_end", "fade_out"]
        distance = 30
    }
    seed = "#4E453F"
    # The colour the screens sit on while they move: this page's background.
    backdrop = "background"
    style = theme
    # A line's questions on a page of its own, as a held word's language has one: every question at once, each
    # set by touch. The line is the address's number; the writing comes in the address.
    # The page colours the reader chose, kept on the device: grey, or black and white.
    state "theme" {
        value = "neutral"
        local = true
        key = "lyrics.theme"
    }
    arg "line" {}
    # The fonts for letters Newsreader lacks, each by its Unicode ranges: Noto serifs, fetched only when a text needs one.
    state "fallbacks" {
        value = [
            { url = "${api_url()}/lyrics/noto_serif.ttf", ranges = "0370-03FF 1F00-1FFF 0400-052F 1C80-1C8F 2DE0-2DFF A640-A69F" },
            { url = "${api_url()}/lyrics/noto_naskh_arabic.ttf", ranges = "0600-06FF 0750-077F 0870-08FF FB50-FDFF FE70-FEFF" },
            { url = "${api_url()}/lyrics/noto_serif_hebrew.ttf", ranges = "0590-05FF FB1D-FB4F" },
            { url = "${api_url()}/lyrics/noto_serif_devanagari.ttf", ranges = "0900-097F A8E0-A8FF 1CD0-1CFF" },
            { url = "${api_url()}/lyrics/noto_serif_bengali.ttf", ranges = "0980-09FF" },
            { url = "${api_url()}/lyrics/noto_serif_tamil.ttf", ranges = "0B80-0BFF" },
            { url = "${api_url()}/lyrics/noto_serif_ethiopic.ttf", ranges = "1200-139F 2D80-2DDF AB00-AB2F" },
            { url = "${api_url()}/lyrics/noto_serif_thai.ttf", ranges = "0E00-0E7F" },
            { url = "${api_url()}/lyrics/noto_serif_georgian.ttf", ranges = "10A0-10FF 1C90-1CBF 2D00-2D2F" },
            { url = "${api_url()}/lyrics/noto_serif_armenian.ttf", ranges = "0530-058F FB13-FB17" },
            { url = "${api_url()}/lyrics/noto_serif_sc.otf", ranges = "2E80-2FDF 3000-30FF 31F0-31FF 3400-4DBF 4E00-9FFF F900-FAFF FF00-FFEF" },
            { url = "${api_url()}/lyrics/noto_serif_kr.otf", ranges = "1100-11FF 3130-318F AC00-D7AF" },
        ]
    }
    state "writing" {
        value = ""
    }
    # The rows the server keeps, as blob/*.rs lays them out: a writing holds its sections, lines, words (parts) and
    # phrases in slots, so each is read by its slot number.
    record "writing" {
        size = 297344
        id = number(64, 8)
        created = number(184, 8)
        version = number(168, 8)
        removed = number(90, 1)
        point_of_view = number(80, 1)
        who = number(81, 1)
        when = number(82, 1)
        place = number(83, 1)
        want_direction = number(84, 1)
        want_effect = number(85, 1)
        audience = number(86, 1)
        insight = number(87, 1)
        response = number(88, 1)
        tone = number(89, 1)
        senses = number(91, 1)
        jobs = number(92, 1)
        stability = number(93, 1)
        language = number(100, 4)
        sections = number(104, 2)
        lines = number(106, 2)
        parts = number(108, 2)
        phrases = number(110, 2)
        title = text(128, 36)
        message = text(192, 64)
        first_line = text(440, 200)
        second_line = text(696, 200)
    }
    record "line" {
        size = 256
        section = number(0, 1)
        senses = number(1, 1)
        new_bit = number(2, 1)
        task_direction = number(3, 1)
        task_effect = number(4, 1)
        obstacle = number(5, 1)
        subtext = number(6, 1)
        who = number(7, 1)
        first_part = number(8, 2)
        parts = number(10, 2)
        language = number(12, 4)
        underline = text(24, 32)
        text = text(56, 200)
    }
    # A line's note, as blob/writing.rs lays it out: slot k of a writing's notes is line k's.
    record "note" {
        size = 256
        text = text(0, 256)
    }
    # The log row, as blob/log.rs lays it out: the app fills in what it saw, the server the rest.
    record "log" {
        size = 256
        sent = number(80, 8)
        writing = number(88, 8)
        slot = number(124, 4)
        count = number(128, 4)
        event = number(136, 2)
        status = number(138, 2)
        level = number(142, 1)
        screen = number(145, 1)
        question = number(146, 1)
        answer = number(147, 1)
    }
    # A write this device has made and not yet got to the server, in the order made: what to send and where. A POST
    # points at its row, table and row number, as a write-ahead log points at data rather than copying it; a PUT is
    # one piece of a kept file.
    record "queued" {
        size = 1152
        method = text(0, 8)
        url = text(8, 640)
        table = text(648, 128)
        row = number(776, 8)
        row_size = number(784, 8)
        piece = number(792, 8)
        total = number(800, 8)
        file = text(808, 128)
        original = text(936, 128)
        writing = number(1064, 8)
        done = number(1100, 1)
    }
    record "section" {
        size = 8
        job = number(0, 1)
        stability = number(1, 1)
    }
    state "queue" {
        value = []
    }
    state "send_wait" {
        value = 30000
    }
    state "login" {
        value = ""
    }
    state "stopped" {
        value = false
    }
    state "logs_status" {
        value = 200
    }
    state "held_rows" {
        value = []
    }
    # The writing's lines, words and phrases, its languages first used first, every language, the languages matching
    # the search; how many of its words are in each of its languages; the words held.
    state "writings" {
        value = []
    }
    state "lines" {
        value = []
    }
    state "loaded" {
        value = false
    }
    # Set when another device's change made this screen reload itself, kept across the reload; the screen says so
    # when it opens again and clears it.
    state "reloaded" {
        value = false
        local = true
        key = "lyrics.reloaded"
    }
    state "sections" {
        value = []
    }
    state "bits" {
        value = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768]
    }
    state "line_questions" {
        value = [
            { field = "task_direction", title = "Wants", short = ["Closer", "Apart", "Keep"], icons = ["Compress", "Expand", "PauseCircle"], label = "What they want", route = 33, question = "What does the speaker want here?", answers = ["To pull them closer", "To push them away", "To keep things as they are"] },
            { field = "task_effect", title = "To what end", short = ["Help", "Use", "Hurt"], icons = ["VolunteerActivism", "Work", "HeartBroken"], label = "To what end", route = 34, question = "Is that meant to help them, use them or hurt them?", answers = ["Help them", "Use them", "Hurt them"] },
            { field = "subtext", title = "Says", label = "What it really says", route = 36, question = "Does it mean more than it says?", answers = ["It means just what it says", "It means more", "It means less", "It means the opposite", "It means something else", "It's hiding something"], short = ["Just that", "More", "Less", "Opposite", "Else", "Hiding"], icons = ["HorizontalRule", "Add", "Remove", "SwapHoriz", "Shuffle", "VisibilityOff"] },
            { field = "obstacle", title = "In the way", label = "What's in the way", route = 35, question = "What stands in the way?", answers = ["Nothing", "The speaker themself", "Another person", "Society", "Nature", "Fate"], short = ["Nothing", "Self", "Person", "Society", "Nature", "Fate"], icons = ["Block", "Person", "PersonOutline", "AccountBalance", "Forest", "Casino"] },
            { field = "new_bit", title = "Turns", short = ["Same", "Turns"], icons = ["Straight", "TurnRight"], label = "Does it turn", route = 32, question = "Does the speaker want something new from this line?", answers = ["No, same as before", "Yes, it turns here"] },
            { field = "who", title = "Said to", label = "Who it's said to", route = 37, question = "Who is this line said to?", answers = ["Themself", "A lover", "Family", "A friend", "An enemy", "A stranger", "A group", "A higher power", "A thing"], short = ["Self", "Lover", "Family", "Friend", "Enemy", "Stranger", "Group", "Higher power", "Thing"], icons = ["Person", "Favorite", "FamilyRestroom", "Handshake", "SentimentVeryDissatisfied", "QuestionMark", "Groups", "WbSunny", "Category"] },
        ]
    }
    # One question at a time, in plain words; field is the row's field the answer is kept in.
    # Each question's route is the ROUTE_ const in blob/log.rs of the field it fills, so a log row can say which question it was.
    # The line panel: the field and answer being saved, and the pad's dot while it is dragged, in dp from the pad's
    # top left. A pad row, top to bottom, is task_direction closer, keep, apart; a column, left to right, is
    # task_effect hurt, use, help: the Mood Meter's layout, pleasant to the right.
    state "pick_field" {
        value = ""
    }
    state "pick_value" {
        value = 0
    }
    state "pad_dragging" {
        value = false
    }
    state "pad_x" {
        value = 0
    }
    state "pad_y" {
        value = 0
    }
    state "pad_directions" {
        value = [1, 3, 2]
    }
    state "pad_effects" {
        value = [3, 2, 1]
    }
    state "pad_cleared" {
        value = false
    }
    # The pad's cells, row by row from the top left, coloured as How We Feel colours its grid: warm where the speaker
    # pulls closer, cool where they push away, red toward hurt, green toward help.
    state "pad_colors" {
        value = ["#E5484D", "#F08C3A", "#F5C542", "#C2668F", "#9E9E9E", "#7FBF6A", "#4C7BD9", "#5BA3B0", "#4CAF7A"]
    }
    # The World control's places, Bronfenbrenner's rings around the speaker (self, close circle, community, culture
    # and beliefs, beyond people): who the line is said to in the upper half, what is in its way in the lower half.
    state "who_spots" {
        value = [{ value = 1, word = "Self", x = 170, y = 148 }, { value = 2, word = "Lover", x = 100, y = 155 }, { value = 3, word = "Family", x = 126, y = 113 }, { value = 4, word = "Friend", x = 214, y = 113 }, { value = 5, word = "Enemy", x = 240, y = 155 }, { value = 7, word = "Group", x = 83, y = 97 }, { value = 6, word = "Stranger", x = 257, y = 97 }, { value = 8, word = "Higher power", x = 170, y = 24 }, { value = 9, word = "Thing", x = 44, y = 65 }]
    }
    state "against_spots" {
        value = [{ value = 2, word = "Self", x = 170, y = 192 }, { value = 3, word = "Person", x = 170, y = 242 }, { value = 4, word = "Society", x = 170, y = 316 }, { value = 5, word = "Nature", x = 54, y = 286 }, { value = 6, word = "Fate", x = 286, y = 286 }]
    }
    # The Honesty control's places, Grice's maxims as a compass: the centre says just what it means; quantity left
    # and right, quality up, relation down-right, manner down-left.
    state "honesty_spots" {
        value = [{ value = 1, word = "Just that", x = 120, y = 120 }, { value = 3, word = "Less", x = 28, y = 120 }, { value = 2, word = "More", x = 212, y = 120 }, { value = 4, word = "Opposite", x = 120, y = 28 }, { value = 5, word = "Other", x = 185, y = 185 }, { value = 6, word = "Hidden", x = 55, y = 185 }]
    }
    state "drag_field" {
        value = ""
    }
    state "drag_x" {
        value = 0
    }
    state "drag_y" {
        value = 0
    }
    # The pad's six places: the left edge, marked with a minus, is Less and the right edge, marked with a plus, is More.
    # Down the middle: Just that, Something else, Hidden, Opposite. fx is the place across the pad as a part of its width.
    state "pad_places" {
        value = [{ v = 1, fx = 0.5, y = 16 }, { v = 5, fx = 0.5, y = 60 }, { v = 6, fx = 0.5, y = 84 }, { v = 4, fx = 0.5, y = 106 }, { v = 3, fx = 0.09, y = 60 }, { v = 2, fx = 0.91, y = 60 }]
    }
    state "pad_width" {
        value = 0
    }
    # Each control's width, measured by its own box, so its stops and drag use the width it is given.
    state "who_width" {
        value = 0
    }
    state "task_direction_width" {
        value = 0
    }
    state "task_effect_width" {
        value = 0
    }
    state "obstacle_width" {
        value = 0
    }
    state "subtext_width" {
        value = 0
    }
    # The line's controls: each stop's stored answer (v) and its word (w). The lever and the knobs run left to right;
    # In the way runs from nothing, through the speaker, out to fate; Said to runs from the speaker, through people
    # nearest first, to a higher power. Each stop has its place on its control.
    state "wants" {
        value = [{ v = 2, w = "Apart" }, { v = 3, w = "Keep" }, { v = 1, w = "Closer" }]
    }
    state "ends" {
        value = [{ v = 3, w = "Hurt" }, { v = 2, w = "Use" }, { v = 1, w = "Help" }]
    }
    state "says" {
        value = [{ v = 3, w = "Less" }, { v = 1, w = "Just that" }, { v = 2, w = "More" }]
    }
    state "says_twists" {
        value = [{ v = 4, w = "Flip", icon = "SwapHoriz" }, { v = 5, w = "Else", icon = "Shuffle" }, { v = 6, w = "Hide", icon = "VisibilityOff" }]
    }
    state "in_way" {
        value = [{ v = 1, w = "Nothing", x = -40, y = 23 }, { v = 2, w = "Self", x = -44, y = -14 }, { v = 3, w = "Person", x = -19, y = -42 }, { v = 4, w = "Society", x = 19, y = -42 }, { v = 5, w = "Nature", x = 44, y = -14 }, { v = 6, w = "Fate", x = 40, y = 23 }]
    }
    state "said_to" {
        value = [{ v = 9, w = "Thing", x = -130, y = 60 }, { v = 1, w = "Self", x = -130, y = 60 }, { v = 2, w = "Lover", x = -117, y = 4 }, { v = 3, w = "Family", x = -81, y = -42 }, { v = 4, w = "Friend", x = -29, y = -67 }, { v = 7, w = "Group", x = 29, y = -67 }, { v = 6, w = "Stranger", x = 81, y = -42 }, { v = 5, w = "Enemy", x = 117, y = 4 }, { v = 8, w = "Higher power", x = 130, y = 60 }]
    }
    state "dial_acc" {
        value = 0
    }
    state "dial_from" {
        value = 0
    }
    # The plugin view's three pads.
    state "says_pads" {
        value = [{ v = 4, w = "Flip" }, { v = 5, w = "Bend" }, { v = 6, w = "Mute" }]
    }
    # Which view the line's controls show: false the plugin view, the default; true the plain view. Kept on the
    # device, so it is the same after a restart.
    state "plain" {
        value = false
        local = true
        key = "lyrics.line_plain"
    }
    state "asked_id" {
        value = 0
    }
    # The writing's notes, one for each line; what is typed in this line's note, what the last save saved, when the
    # last key was typed, and the rows a save builds.
    state "notes" {
        value = []
    }
    state "note_typed" {
        value = ""
    }
    state "note_saved" {
        value = ""
    }
    state "note_typed_at" {
        value = 0
    }
    state "note_sending" {
        value = ""
    }
    state "built_notes" {
        value = []
    }
    load {
        if {
            when = reloaded
            snackbar {
                text = "This writing changed on another device, so it was reloaded."
            }
            set {
                name = "reloaded"
                value = false
            }
        }
        set {
            name = "loaded"
            value = false
        }
        set {
            name = "asked_id"
            value = number(line)
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings"
            as = "writing"
            row = number(writing)
            into = "writings"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.lines"
            as = "line"
            into = "lines"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.sections"
            as = "section"
            into = "sections"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.notes"
            as = "note"
            into = "notes"
        }
        set {
            name = "note_saved"
            value = asked_id < size(notes) ? notes[asked_id].text : ""
        }
        set {
            name = "note_typed"
            value = note_saved
        }
        set {
            name = "loaded"
            value = true
        }
        # Logged as EVENT_SCREEN_OPENED (100).
        call {
            name = "table.append"
            table = "api.lyrics.logs"
            body = record("log", { sent = now(), event = 100, screen = 5, writing = size(writings) > 0 ? writings[0].id : 0, slot = number(line) + 1 })
        }
        launch {
            name = "send"
            steps = "send"
        }
        launch {
            name = "send_logs"
            steps = "send_logs"
        }
    }


    # The sender: the queued writes go to the server in order, in the background, as Google's offline-first guide
    # has sync run apart from the screen. A write under a writing carries If-Match with the version this device
    # holds for it (HTTP's precondition); a 412 means the writing changed on another device: its queued writes are
    # dropped, the server's copy replaces this device's, and the screen reopens. Any other failure waits 30 s, then
    # twice as long each time up to 5 hours, WorkManager's backoff; offline it waits for the system's online signal.
    # Nothing is sent while the device holds no login for this server; the screen reads it and sends it itself with
    # basic on every call. The server still checks every call, and a 401 stops the sender.
    steps "send" {
        # The login the device holds for this server, as the reader's login box saved it: one line per site,
        # "address\trealm\tpath\tusername:password". This screen sends it itself, with basic on each call; none, nothing is sent.
        set {
            name = "login"
            value = ""
        }
        for {
            over = split(kept("http.basic"), "\n")
            as = "saved"
            if {
                when = starts_with(saved, "${api_url()}\t")
                set {
                    name = "login"
                    value = split(saved, "\t")[3]
                }
            }
        }
        set {
            name = "send_wait"
            value = 30000
        }
        call {
            name = "table.read"
            table = "api.lyrics.queue"
            as = "queued"
            where = "done"
            is = 0
            into = "queue"
        }
        set {
            name = "stopped"
            value = false
        }
        set {
            name = "sent_some"
            value = false
        }
        while {
            when = size(queue) > 0 && !stopped && login != ""
            if {
                when = !online()
                call {
                    name = "online.wait"
                }
                else {
                    set {
                        name = "q"
                        value = queue[0]
                    }
                    set {
                        name = "drop"
                        value = false
                    }
                    set {
                        name = "send_status"
                        value = 0
                    }
                    set {
                        name = "got_tag"
                        value = ""
                    }
                    set {
                        name = "created"
                        value = []
                    }
                    call {
                        name = "table.read"
                        table = "api.lyrics.writings"
                        as = "writing"
                        row = q.writing
                        into = "queued_writing"
                    }
                    set {
                        name = "w_at"
                        value = size(queued_writing) > 0 ? 0 : -1
                    }
                    set {
                        name = "if_match"
                        value = w_at >= 0 && queued_writing[0].version > 0 ? [["If-Match", "\"${queued_writing[0].version}\""]] : []
                    }
                    # The address, with the writing's id on the server in it: its row there, which a new writing has once its own POST is answered.
                    set {
                        name = "send_url"
                        value = w_at >= 0 ? replace(q.url, "{id}", "${queued_writing[0].id}") : q.url
                    }
                    if {
                        when = q.method == "POST"
                        call {
                            name = "table.read"
                            table = q.table
                            at = q.row * q.row_size
                            count = q.row_size
                            into = "held_bytes"
                        }
                        if {
                            when = bytes_len(held_bytes) == q.row_size
                            if {
                                when = q.table == "api.lyrics.writings"
                                # A new writing: the server answers with the row it made, whose id is its place there.
                                call {
                                    name = "http.post"
                                    basic = login
                                    status_into = "send_status"
                                    url = send_url
                                    body = held_bytes
                                    headers = if_match
                                    header = "ETag"
                                    header_into = "got_tag"
                                    as = "writing"
                                    into = "created"
                                    or = []
                                }
                                else {
                                    call {
                                        name = "http.post"
                                        basic = login
                                        status_into = "send_status"
                                        url = send_url
                                        body = held_bytes
                                        headers = if_match
                                        header = "ETag"
                                        header_into = "got_tag"
                                        or = ""
                                    }
                                }
                            }
                            else {
                                # The row is gone from the table (cut after this write was queued): nothing to send.
                                set {
                                    name = "send_status"
                                    value = 200
                                }
                            }
                        }
                    }
                    if {
                        when = q.method == "PATCH"
                        call {
                            name = "http.patch"
                            basic = login
                            status_into = "send_status"
                            url = send_url
                            headers = if_match
                            header = "ETag"
                            header_into = "got_tag"
                            or = ""
                        }
                    }
                    if {
                        when = q.method == "PUT"
                        # The server says which pieces it has; one it lacks goes up from the kept file.
                        call {
                            name = "http.bytes"
                            basic = login
                            status_into = "send_status"
                            url = "${send_url}/have"
                            file = q.file
                            into = "have"
                            or = bytes_new(0)
                        }
                        if {
                            when = send_status == 404
                            set {
                                name = "have"
                                value = bytes_new(0)
                            }
                            set {
                                name = "send_status"
                                value = 200
                            }
                        }
                        if {
                            when = send_status >= 200 && send_status < 300 && !(bytes_len(have) > q.piece && bytes_number(have, q.piece, 1) == 1)
                            call {
                                name = "file.read"
                                file = q.file
                                at = q.piece * 1048576
                                count = 1048576
                                into = "piece_bytes"
                            }
                            call {
                                name = "http.put"
                                basic = login
                                status_into = "send_status"
                                url = "${send_url}/${q.piece}"
                                of = q.total
                                file = q.file
                                original = q.original
                                body = piece_bytes
                                or = ""
                            }
                        }
                    }
                    if {
                        when = send_status >= 200 && send_status < 300
                        set {
                            name = "drop"
                            value = true
                        }
                        if {
                            when = got_tag != "" && w_at >= 0
                            call {
                                name = "table.write"
                                table = "api.lyrics.writings"
                                as = "writing"
                                row = q.writing
                                set = { version = number(replace(got_tag, "\"", "")) }
                            }
                        }
                        if {
                            when = q.method == "POST" && q.table == "api.lyrics.writings" && size(created) > 0
                            call {
                                name = "table.write"
                                table = "api.lyrics.writings"
                                as = "writing"
                                row = q.writing
                                set = { id = created[0].id }
                            }
                        }
                        else {
                            if {
                                when = send_status == 401
                                # No login the server takes: the sender stops here, and Sync is where the user signs in.
                                set {
                                    name = "stopped"
                                    value = true
                                }
                            }
                            if {
                                when = send_status == 412
                                call {
                                    name = "table.update"
                                    table = "api.lyrics.queue"
                                    as = "queued"
                                    into = "held"
                                    update = rows_without(held, "writing", q.writing)
                                }
                                set {
                                    name = "send_status"
                                    value = 0
                                }
                                call {
                                    name = "http.bytes"
                                    basic = login
                                    status_into = "send_status"
                                    url = "${api_url()}/api/lyrics/writings"
                                    id = queued_writing[0].id
                                    as = "writing"
                                    into = "fresh"
                                    or = []
                                }
                                if {
                                    when = send_status >= 200 && send_status < 300 && size(fresh) > 0
                                    call {
                                        name = "table.write"
                                        table = "api.lyrics.writings"
                                        as = "writing"
                                        row = q.writing
                                        body = fresh
                                    }
                                }
                                for {
                                    over = ["sections", "lines", "parts", "phrases", "notes"]
                                    as = "part_name"
                                    set {
                                        name = "send_status"
                                        value = 0
                                    }
                                    call {
                                        name = "http.bytes"
                                        basic = login
                                        status_into = "send_status"
                                        url = "${api_url()}/api/lyrics/writings/${queued_writing[0].id}/${part_name}"
                                        into = "fresh_part"
                                        or = bytes_new(0)
                                    }
                                    if {
                                        when = send_status >= 200 && send_status < 300
                                        call {
                                            name = "table.set"
                                            table = "api.lyrics.writings.${q.writing}.${part_name}"
                                            body = fresh_part
                                        }
                                    }
                                }
                                set {
                                    name = "reloaded"
                                    value = true
                                }
                                # Logged as EVENT_WRITING_RELOADED (109), a warning (13).
                                call {
                                    name = "table.append"
                                    table = "api.lyrics.logs"
                                    body = record("log", { sent = now(), event = 109, level = 13, status = 412, screen = 5, writing = queued_writing[0].id })
                                }
                                reopen {}
                                set {
                                    name = "send_status"
                                    value = 0
                                }
                                else {
                                    if {
                                        when = stopped
                                        else {
                                            wait {
                                                millis = send_wait
                                            }
                                            set {
                                                name = "send_wait"
                                                value = min(send_wait * 2, 18000000)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if {
                        when = drop
                        # The change is marked sent where it sits, one byte; the list is not rewritten.
                        call {
                            name = "table.write"
                            table = "api.lyrics.queue"
                            as = "queued"
                            where = "done"
                            is = 0
                            set = { done = 1 }
                        }
                        set {
                            name = "sent_some"
                            value = true
                        }
                        set {
                            name = "send_wait"
                            value = 30000
                        }
                    }
                }
            }
            call {
                name = "table.read"
                table = "api.lyrics.queue"
                as = "queued"
                where = "done"
                is = 0
                into = "queue"
            }
        }
        # Every change sent: the list is emptied once, in one step, and only if none was added meanwhile.
        if {
            when = sent_some && !stopped
            call {
                name = "table.update"
                table = "api.lyrics.queue"
                as = "queued"
                into = "held"
                update = size(held) > 0 && find(held, "done", 0) < 0 ? bytes_new(0) : held
            }
        }
    }

    # The logs' sender: the rows kept on the device go up 100 a request (as Segment's and Firebase's uploaders send),
    # each sent batch cut off the table; a failed request waits 30 s, doubling to 5 hours (WorkManager's backoff).
    steps "send_logs" {
        set {
            name = "logs_wait"
            value = 30000
        }
        set {
            name = "logs_status"
            value = 200
        }
        call {
            name = "table.read"
            table = "api.lyrics.logs"
            into = "log_bytes"
        }
        while {
            when = bytes_len(log_bytes) > 0 && logs_status != 401
            if {
                when = !online()
                call {
                    name = "online.wait"
                }
                else {
                    set {
                        name = "logs_status"
                        value = 0
                    }
                    set {
                        name = "sent_len"
                        value = min(bytes_len(log_bytes), 25600)
                    }
                    call {
                        name = "http.post"
                        status_into = "logs_status"
                        url = "${api_url()}/api/lyrics/logs"
                        body = bytes_slice(log_bytes, 0, sent_len)
                        or = ""
                    }
                    if {
                        when = logs_status >= 200 && logs_status < 300
                        call {
                            name = "table.update"
                            table = "api.lyrics.logs"
                            into = "held"
                            update = bytes_slice(held, sent_len, bytes_len(held) - sent_len)
                        }
                        else {
                            if {
                                when = logs_status == 401
                                else {
                                    wait {
                                        millis = logs_wait
                                    }
                                    set {
                                        name = "logs_wait"
                                        value = min(logs_wait * 2, 18000000)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            call {
                name = "table.read"
                table = "api.lyrics.logs"
                into = "log_bytes"
            }
        }
    }

    # The sender: the queued writes go to the server in order, in the background, as Google's offline-first guide
    # has sync run apart from the screen. A write under a writing carries If-Match with the version this device
    # holds for it (HTTP's precondition); a 412 means the writing changed on another device: its queued writes are
    # dropped, the server's copy replaces this device's, and the screen reopens. Any other failure waits 30 s, then
    # twice as long each time up to 5 hours, WorkManager's backoff; offline it waits for the system's online signal.
    # Nothing is sent while the device holds no login for this server; the screen reads it and sends it itself with
    # basic on every call. The server still checks every call, and a 401 stops the sender.
    # One line answer saved as a picked answer is: on the device, queued for the server, logged as EVENT_ANSWER_PICKED
    # (105). pick_field names the line's field, pick_value its answer, 0 when cleared.
    # The note saves itself a second after the last key, as the editor's text does.
    steps "note_autosave" {
        while {
            when = note_saved != note_typed
            while {
                when = now() - note_typed_at < 1000
                wait {
                    millis = 100
                }
            }
            run {
                steps = "save_note"
            }
        }
    }

    # This line's note is kept on the device beside the lines, a row for every line, and queued for the server.
    steps "save_note" {
        set {
            name = "note_sending"
            value = note_typed
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.notes"
            as = "note"
            into = "notes"
        }
        set {
            name = "built_notes"
            value = []
        }
        for {
            over = range(0, size(lines))
            as = "ni"
            set {
                name = "built_notes"
                value = append(built_notes, record("note", { text = ni == asked_id ? note_sending : ni < size(notes) ? notes[ni].text : "" }))
            }
        }
        call {
            name = "table.set"
            table = "api.lyrics.writings.${writing}.notes"
            body = bytes_join(built_notes)
        }
        call {
            name = "table.append"
            table = "api.lyrics.queue"
            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${asked_id}/note?value=${url_encode(note_sending)}", writing = number(writing) })
        }
        launch {
            name = "send"
            steps = "send"
        }
        set {
            name = "note_saved"
            value = note_sending
        }
    }

    steps "pick_line" {
        # Logged as EVENT_ANSWER_PICKED (105), with the question and the answer.
        call {
            name = "table.append"
            table = "api.lyrics.logs"
            body = record("log", { sent = now(), event = 105, screen = 5, writing = size(writings) > 0 ? writings[0].id : 0, slot = asked_id + 1, question = line_questions[find(line_questions, "field", pick_field)].route, answer = pick_value })
        }
        launch {
            name = "send_logs"
            steps = "send_logs"
        }
        call {
            name = "table.update"
            table = "api.lyrics.writings.${writing}.lines"
            as = "line"
            into = "held_rows"
            update = rows_put(held_rows, asked_id, pick_field, pick_value)
        }
        call {
            name = "table.append"
            table = "api.lyrics.queue"
            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${asked_id}/${pick_field}?value=${url_encode(pick_value)}", writing = number(writing) })
        }
        launch {
            name = "send"
            steps = "send"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.lines"
            as = "line"
            into = "lines"
        }
        set {
            name = "senses_all"
            value = 0
        }
        for {
            over = lines
            as = "line"
            set {
                name = "senses_all"
                value = senses_all + line.senses - bit_and(senses_all, line.senses)
            }
        }
        set {
            name = "jobs_all"
            value = 0
        }
        set {
            name = "stability_all"
            value = 0
        }
        for {
            over = sections
            as = "section"
            if {
                when = section.job > 0
                set {
                    name = "jobs_all"
                    value = jobs_all + bits[section.job - 1] - bit_and(jobs_all, bits[section.job - 1])
                }
            }
            if {
                when = section.stability > 0
                set {
                    name = "stability_all"
                    value = stability_all + bits[section.stability - 1] - bit_and(stability_all, bits[section.stability - 1])
                }
            }
        }
        call {
            name = "table.write"
            table = "api.lyrics.writings"
            as = "writing"
            row = number(writing)
            set = { senses = senses_all }
        }
        call {
            name = "table.append"
            table = "api.lyrics.queue"
            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/senses?value=${url_encode(senses_all)}", writing = number(writing) })
        }
        launch {
            name = "send"
            steps = "send"
        }
        call {
            name = "table.write"
            table = "api.lyrics.writings"
            as = "writing"
            row = number(writing)
            set = { jobs = jobs_all }
        }
        call {
            name = "table.append"
            table = "api.lyrics.queue"
            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/jobs?value=${url_encode(jobs_all)}", writing = number(writing) })
        }
        launch {
            name = "send"
            steps = "send"
        }
        call {
            name = "table.write"
            table = "api.lyrics.writings"
            as = "writing"
            row = number(writing)
            set = { stability = stability_all }
        }
        call {
            name = "table.append"
            table = "api.lyrics.queue"
            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/stability?value=${url_encode(stability_all)}", writing = number(writing) })
        }
        launch {
            name = "send"
            steps = "send"
        }
    }

    scaffold {
        fill_max_size = true
        wrap_content_width = "center"
        width_in_max = "expanded"
        fill_max_width = true
        top_app_bar {
            title = ""
            back = true
            # One back button across the pages: it stays in its place while a page slides.
            back_shared_bounds = "back"
            actions {
                # The view toggle: filled while the plugin view shows.
                icon_button {
                    icon = "AutoAwesome"
                    description = plain ? "Plugin view" : "Plain view"
                    filled = true
                    checked = !plain
                    on_click {
                        set {
                            name = "plain"
                            value = !plain
                        }
                    }
                }
            }
        }
        if {
            when = loaded && asked_id < size(lines)
            for {
                over = [lines[asked_id]]
                as = "row"
                column {
                    fill_max_size = true
                    scroll = "vertical"
                    padding_horizontal = 24
                    padding_bottom = 16
                    spaced_by = 12
                    text {
                        value = row.text
                        font = "${api_url()}/lyrics/newsreader.ttf"
                        fallback_fonts = fallbacks
                        font_size = 28
                        line_height = 36
                    }
                    # The author's own note on the line, what the controls cannot say, saves itself as it is typed.
                    effect {
                        keys = [note_typed]
                        if {
                            when = note_typed != note_saved
                            set {
                                name = "note_typed_at"
                                value = now()
                            }
                            launch {
                                name = "note_autosave"
                                steps = "note_autosave"
                            }
                        }
                    }
                    # Two views of the same controls, switched by the toggle in the top bar and kept on the device: the plugin view,
                    # the default, and the plain view.
                    if {
                        when = plain
                        # Each question is its own control, its kind chosen by the kind of answer, as on a synth's panel: a lever for a
                        # direction with a rest, a gauge knob for bad to good, a volume knob with buttons for an amount or a twist, a
                        # scale with named ends for how far something sits from the speaker, a switch for yes or no. Tap a place or drag; the chosen place again
                        # clears it.
                        column {
                            spaced_by = 10
                            # The note is a card like the others, holding Material's text area: its name, and a box of one height
                            # where a long note wraps and scrolls inside, so the cards under it never move.
                            column {
                                shape = "rounded:16"
                                background = "surface_container"
                                padding = 12
                                spaced_by = 6
                                text {
                                    value = "Note"
                                    style = "label_large"
                                    color = "on_surface_variant"
                                }
                                box {
                                    fill_max_width = true
                                    height = 96
                                    shape = "rounded:12"
                                    background = "surface"
                                    text_field {
                                        value = note_typed
                                        filled = true
                                        bare = true
                                        placeholder = "Write a note on this line"
                                        style = "body_medium"
                                        fill_max_size = true
                                        # It takes what fits its slot and the queued address.
                                        on_change {
                                            if {
                                                when = replace(bytes_text(record("note", { text = it }), 0, 256), chr(0), "") == it && len(url_encode(it)) <= 560
                                                set {
                                                    name = "note_typed"
                                                    value = it
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            column {
                                shape = "rounded:16"
                                background = "surface_container"
                                padding = 12
                                spaced_by = 6
                                row {
                                    fill_max_width = true
                                    align = "center"
                                    text {
                                        value = "Wants"
                                        style = "label_large"
                                        color = "on_surface_variant"
                                        weight = 1
                                    }
                                    text {
                                        value = find(wants, "v", get(row, "task_direction")) >= 0 ? wants[find(wants, "v", get(row, "task_direction"))].w : "—"
                                        style = "title_medium"
                                    }
                                }
                                for {
                                    over = [drag_field == "task_direction" ? floor(drag_x * 3 / task_direction_width) : find(wants, "v", get(row, "task_direction"))]
                                    as = "at"
                                    constraints {
                                        fill_max_width = true
                                        into = "task_direction_width"
                                        box {
                                            fill_max_width = true
                                            height = 44
                                            content_align = "center"
                                            on_drag_start {
                                                set {
                                                    name = "drag_field"
                                                    value = "task_direction"
                                                }
                                                set {
                                                    name = "drag_x"
                                                    value = find(wants, "v", get(row, "task_direction")) < 0 ? task_direction_width / 2 : (find(wants, "v", get(row, "task_direction")) + 0.5) * task_direction_width / 3
                                                }
                                            }
                                            on_drag {
                                                set {
                                                    name = "drag_x"
                                                    value = max(0, min(task_direction_width - 1, drag_x + delta_x))
                                                }
                                            }
                                            on_drag_end {
                                                set {
                                                    name = "pick_field"
                                                    value = "task_direction"
                                                }
                                                set {
                                                    name = "pick_value"
                                                    value = wants[floor(drag_x * 3 / task_direction_width)].v
                                                }
                                                if {
                                                    when = pick_value != get(lines[asked_id], "task_direction")
                                                    run {
                                                        steps = "pick_line"
                                                    }
                                                }
                                                set {
                                                    name = "drag_field"
                                                    value = ""
                                                }
                                            }
                                            box {
                                                fill_max_width = true
                                                height = 6
                                                shape = "circle"
                                                background = "outline_variant"
                                            }
                                            box {
                                                width = 2
                                                height = 22
                                                background = "on_surface_variant"
                                            }
                                            if {
                                                when = at >= 0
                                                box {
                                                    width = 26
                                                    height = 38
                                                    shape = "rounded:7"
                                                    background = "on_surface"
                                                    offset_x = (at - 1) * task_direction_width / 3
                                                }
                                            }
                                            row {
                                                for {
                                                    over = range(0, 3)
                                                    as = "i"
                                                    box {
                                                        width = task_direction_width / 3
                                                        height = 44
                                                        indication = null
                                                        on_click {
                                                            set {
                                                                name = "pick_field"
                                                                value = "task_direction"
                                                            }
                                                            set {
                                                                name = "pick_value"
                                                                value = get(row, "task_direction") == wants[i].v ? 0 : wants[i].v
                                                            }
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                row {
                                    fill_max_width = true
                                    arrangement = "space_between"
                                    text {
                                        value = wants[0].w
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    text {
                                        value = wants[2].w
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                }
                            }
                            row {
                                fill_max_width = true
                                spaced_by = 12
                                column {
                                    weight = 1
                                    align = "center"
                                    shape = "rounded:16"
                                    background = "surface_container"
                                    padding = 12
                                    spaced_by = 6
                                    row {
                                        fill_max_width = true
                                        align = "center"
                                        text {
                                            value = "To what end"
                                            style = "label_large"
                                            color = "on_surface_variant"
                                            weight = 1
                                        }
                                        text {
                                            value = find(ends, "v", get(row, "task_effect")) >= 0 ? ends[find(ends, "v", get(row, "task_effect"))].w : "—"
                                            style = "title_medium"
                                        }
                                    }
                                    for {
                                        over = [drag_field == "task_effect" ? floor(drag_x * 3 / task_effect_width) : find(ends, "v", get(row, "task_effect"))]
                                        as = "at"
                                        constraints {
                                            fill_max_width = true
                                            into = "task_effect_width"
                                            box {
                                                fill_max_width = true
                                                height = 96
                                                content_align = "center"
                                                on_drag_start {
                                                    set {
                                                        name = "drag_field"
                                                        value = "task_effect"
                                                    }
                                                    set {
                                                        name = "drag_x"
                                                        value = find(ends, "v", get(row, "task_effect")) < 0 ? task_effect_width / 2 : (find(ends, "v", get(row, "task_effect")) + 0.5) * task_effect_width / 3
                                                    }
                                                }
                                                on_drag {
                                                    set {
                                                        name = "drag_x"
                                                        value = max(0, min(task_effect_width - 1, drag_x + delta_x))
                                                    }
                                                }
                                                on_drag_end {
                                                    set {
                                                        name = "pick_field"
                                                        value = "task_effect"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = ends[floor(drag_x * 3 / task_effect_width)].v
                                                    }
                                                    if {
                                                        when = pick_value != get(lines[asked_id], "task_effect")
                                                        run {
                                                            steps = "pick_line"
                                                        }
                                                    }
                                                    set {
                                                        name = "drag_field"
                                                        value = ""
                                                    }
                                                }
                                                arc {
                                                    width = 92
                                                    height = 92
                                                    start = 150
                                                    sweep = 76
                                                    stroke = 7
                                                    color = "#E5484D"
                                                    alpha = at == 0 ? 1 : 0.3
                                                }
                                                arc {
                                                    width = 92
                                                    height = 92
                                                    start = 232
                                                    sweep = 76
                                                    stroke = 7
                                                    color = "#9E9E9E"
                                                    alpha = at == 1 ? 1 : 0.3
                                                }
                                                arc {
                                                    width = 92
                                                    height = 92
                                                    start = 314
                                                    sweep = 76
                                                    stroke = 7
                                                    color = "#4CAF7A"
                                                    alpha = at == 2 ? 1 : 0.3
                                                }
                                                box {
                                                    width = 50
                                                    height = 50
                                                    shape = "circle"
                                                    background = "surface"
                                                    border = 1
                                                    border_color = "outline_variant"
                                                }
                                                if {
                                                    when = at >= 0
                                                    column {
                                                        width = 50
                                                        height = 50
                                                        align = "center"
                                                        rotate = (at - 1) * 80
                                                        box {
                                                            width = 4
                                                            height = 20
                                                            shape = "circle"
                                                            background = "on_surface"
                                                        }
                                                    }
                                                }
                                                row {
                                                    for {
                                                        over = range(0, 3)
                                                        as = "i"
                                                        box {
                                                            width = task_effect_width / 3
                                                            height = 96
                                                            indication = null
                                                            on_click {
                                                                set {
                                                                    name = "pick_field"
                                                                    value = "task_effect"
                                                                }
                                                                set {
                                                                    name = "pick_value"
                                                                    value = get(row, "task_effect") == ends[i].v ? 0 : ends[i].v
                                                                }
                                                                run {
                                                                    steps = "pick_line"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        width = 141
                                        arrangement = "space_between"
                                        text {
                                            value = ends[0].w
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        text {
                                            value = ends[2].w
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                                column {
                                    weight = 1
                                    align = "center"
                                    shape = "rounded:16"
                                    background = "surface_container"
                                    padding = 12
                                    spaced_by = 6
                                    row {
                                        fill_max_width = true
                                        align = "center"
                                        text {
                                            value = "In the way"
                                            style = "label_large"
                                            color = "on_surface_variant"
                                            weight = 1
                                        }
                                        text {
                                            value = find(in_way, "v", get(row, "obstacle")) >= 0 ? in_way[find(in_way, "v", get(row, "obstacle"))].w : "—"
                                            style = "title_medium"
                                        }
                                    }
                                    for {
                                        over = [drag_field == "obstacle" ? floor(drag_x * 6 / obstacle_width) : find(in_way, "v", get(row, "obstacle"))]
                                        as = "at"
                                        constraints {
                                            fill_max_width = true
                                            into = "obstacle_width"
                                            box {
                                                fill_max_width = true
                                                height = 96
                                                content_align = "center"
                                                on_drag_start {
                                                    set {
                                                        name = "drag_field"
                                                        value = "obstacle"
                                                    }
                                                    set {
                                                        name = "drag_x"
                                                        value = find(in_way, "v", get(row, "obstacle")) < 0 ? 0 : (find(in_way, "v", get(row, "obstacle")) + 0.5) * obstacle_width / 6
                                                    }
                                                }
                                                on_drag {
                                                    set {
                                                        name = "drag_x"
                                                        value = max(0, min(obstacle_width - 1, drag_x + delta_x))
                                                    }
                                                }
                                                on_drag_end {
                                                    set {
                                                        name = "pick_field"
                                                        value = "obstacle"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = in_way[floor(drag_x * 6 / obstacle_width)].v
                                                    }
                                                    if {
                                                        when = pick_value != get(lines[asked_id], "obstacle")
                                                        run {
                                                            steps = "pick_line"
                                                        }
                                                    }
                                                    set {
                                                        name = "drag_field"
                                                        value = ""
                                                    }
                                                }
                                                arc {
                                                    width = 92
                                                    height = 92
                                                    start = 150
                                                    sweep = 240
                                                    stroke = 6
                                                    color = "outline_variant"
                                                }
                                                if {
                                                    when = at > 0
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 150
                                                        sweep = at * 48.0
                                                        stroke = 6
                                                        color = "on_surface"
                                                    }
                                                }
                                                box {
                                                    width = 50
                                                    height = 50
                                                    shape = "circle"
                                                    background = "surface"
                                                    border = 1
                                                    border_color = "outline_variant"
                                                }
                                                if {
                                                    when = at >= 0
                                                    column {
                                                        width = 50
                                                        height = 50
                                                        align = "center"
                                                        rotate = at * 48.0 - 120
                                                        box {
                                                            width = 4
                                                            height = 20
                                                            shape = "circle"
                                                            background = "on_surface"
                                                        }
                                                    }
                                                }
                                                for {
                                                    over = range(0, 6)
                                                    as = "i"
                                                    box {
                                                        width = 26
                                                        height = 26
                                                        offset_x = in_way[i].x
                                                        offset_y = in_way[i].y
                                                        content_align = "center"
                                                        indication = null
                                                        on_click {
                                                            set {
                                                                name = "pick_field"
                                                                value = "obstacle"
                                                            }
                                                            set {
                                                                name = "pick_value"
                                                                value = get(row, "obstacle") == in_way[i].v ? 0 : in_way[i].v
                                                            }
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        width = 141
                                        arrangement = "space_between"
                                        text {
                                            value = in_way[0].w
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        text {
                                            value = in_way[5].w
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                            }
                            column {
                                shape = "rounded:16"
                                background = "surface_container"
                                padding = 12
                                spaced_by = 6
                                row {
                                    fill_max_width = true
                                    align = "center"
                                    text {
                                        value = "Says"
                                        style = "label_large"
                                        color = "on_surface_variant"
                                        weight = 1
                                    }
                                    text {
                                        value = find(says, "v", row.subtext) >= 0 ? says[find(says, "v", row.subtext)].w : find(says_twists, "v", row.subtext) >= 0 ? says_twists[find(says_twists, "v", row.subtext)].w : "—"
                                        style = "title_medium"
                                    }
                                }
                                row {
                                    fill_max_width = true
                                    spaced_by = 12
                                    align = "center"
                                    column {
                                        weight = 1
                                        align = "center"
                                        spaced_by = 6
                                        for {
                                            over = [drag_field == "subtext" ? floor(drag_x * 3 / subtext_width) : find(says, "v", get(row, "subtext"))]
                                            as = "at"
                                            constraints {
                                                fill_max_width = true
                                                into = "subtext_width"
                                                box {
                                                    fill_max_width = true
                                                    height = 96
                                                    content_align = "center"
                                                    on_drag_start {
                                                        set {
                                                            name = "drag_field"
                                                            value = "subtext"
                                                        }
                                                        set {
                                                            name = "drag_x"
                                                            value = find(says, "v", get(row, "subtext")) < 0 ? subtext_width / 2 : (find(says, "v", get(row, "subtext")) + 0.5) * subtext_width / 3
                                                        }
                                                    }
                                                    on_drag {
                                                        set {
                                                            name = "drag_x"
                                                            value = max(0, min(subtext_width - 1, drag_x + delta_x))
                                                        }
                                                    }
                                                    on_drag_end {
                                                        set {
                                                            name = "pick_field"
                                                            value = "subtext"
                                                        }
                                                        set {
                                                            name = "pick_value"
                                                            value = says[floor(drag_x * 3 / subtext_width)].v
                                                        }
                                                        if {
                                                            when = pick_value != get(lines[asked_id], "subtext")
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                        set {
                                                            name = "drag_field"
                                                            value = ""
                                                        }
                                                    }
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 150
                                                        sweep = 240
                                                        stroke = 6
                                                        color = "outline_variant"
                                                    }
                                                    if {
                                                        when = at >= 0
                                                        arc {
                                                            width = 92
                                                            height = 92
                                                            start = 150
                                                            sweep = 40 + at * 80
                                                            stroke = 6
                                                            color = "on_surface"
                                                        }
                                                    }
                                                    box {
                                                        width = 50
                                                        height = 50
                                                        shape = "circle"
                                                        background = "surface"
                                                        border = 1
                                                        border_color = "outline_variant"
                                                    }
                                                    if {
                                                        when = at >= 0
                                                        column {
                                                            width = 50
                                                            height = 50
                                                            align = "center"
                                                            rotate = (at - 1) * 80
                                                            box {
                                                                width = 4
                                                                height = 20
                                                                shape = "circle"
                                                                background = "on_surface"
                                                            }
                                                        }
                                                    }
                                                    row {
                                                        for {
                                                            over = range(0, 3)
                                                            as = "i"
                                                            box {
                                                                width = subtext_width / 3
                                                                height = 96
                                                                indication = null
                                                                on_click {
                                                                    set {
                                                                        name = "pick_field"
                                                                        value = "subtext"
                                                                    }
                                                                    set {
                                                                        name = "pick_value"
                                                                        value = get(row, "subtext") == says[i].v ? 0 : says[i].v
                                                                    }
                                                                    run {
                                                                        steps = "pick_line"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        row {
                                            width = 141
                                            arrangement = "space_between"
                                            text {
                                                value = says[0].w
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                            text {
                                                value = says[2].w
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                        }
                                    }
                                    column {
                                        weight = 1
                                        spaced_by = 6
                                        for {
                                            over = says_twists
                                            as = "twist"
                                            row {
                                                fill_max_width = true
                                                height = 34
                                                align = "center"
                                                shape = "rounded:10"
                                                background = row.subtext == twist.v ? "on_surface" : "surface"
                                                padding_horizontal = 12
                                                spaced_by = 8
                                                on_click {
                                                    set {
                                                        name = "pick_field"
                                                        value = "subtext"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = row.subtext == twist.v ? 0 : twist.v
                                                    }
                                                    run {
                                                        steps = "pick_line"
                                                    }
                                                }
                                                icon {
                                                    name = twist.icon
                                                    tint = row.subtext == twist.v ? "surface" : "on_surface_variant"
                                                    width = 18
                                                    height = 18
                                                }
                                                text {
                                                    value = twist.w
                                                    style = "label_large"
                                                    color = row.subtext == twist.v ? "surface" : "on_surface"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            column {
                                shape = "rounded:16"
                                background = "surface_container"
                                padding = 12
                                spaced_by = 6
                                row {
                                    fill_max_width = true
                                    align = "center"
                                    text {
                                        value = "Said to"
                                        style = "label_large"
                                        color = "on_surface_variant"
                                        weight = 1
                                    }
                                    text {
                                        value = find(said_to, "v", get(row, "who")) >= 0 ? said_to[find(said_to, "v", get(row, "who"))].w : "—"
                                        style = "title_medium"
                                    }
                                }
                                for {
                                    over = [drag_field == "who" ? floor(drag_x * 9 / who_width) : find(said_to, "v", row.who)]
                                    as = "at"
                                    constraints {
                                        fill_max_width = true
                                        into = "who_width"
                                        box {
                                            fill_max_width = true
                                            height = 44
                                            content_align = "center"
                                            on_drag_start {
                                                set {
                                                    name = "drag_field"
                                                    value = "who"
                                                }
                                                set {
                                                    name = "drag_x"
                                                    value = find(said_to, "v", row.who) < 0 ? 0 : (find(said_to, "v", row.who) + 0.5) * who_width / 9
                                                }
                                            }
                                            on_drag {
                                                set {
                                                    name = "drag_x"
                                                    value = max(0, min(who_width - 1, drag_x + delta_x))
                                                }
                                            }
                                            on_drag_end {
                                                set {
                                                    name = "pick_field"
                                                    value = "who"
                                                }
                                                set {
                                                    name = "pick_value"
                                                    value = said_to[floor(drag_x * 9 / who_width)].v
                                                }
                                                if {
                                                    when = pick_value != lines[asked_id].who
                                                    run {
                                                        steps = "pick_line"
                                                    }
                                                }
                                                set {
                                                    name = "drag_field"
                                                    value = ""
                                                }
                                            }
                                            box {
                                                width = who_width * 8 / 9
                                                height = 6
                                                shape = "circle"
                                                background = "outline_variant"
                                            }
                                            if {
                                                when = at > 0
                                                box {
                                                    width = at * who_width / 9
                                                    height = 6
                                                    shape = "circle"
                                                    background = "on_surface"
                                                    offset_x = (at - 8) * who_width / 18
                                                }
                                            }
                                            row {
                                                for {
                                                    over = range(0, 9)
                                                    as = "i"
                                                    box {
                                                        width = who_width / 9
                                                        height = 44
                                                        content_align = "center"
                                                        indication = null
                                                        on_click {
                                                            set {
                                                                name = "pick_field"
                                                                value = "who"
                                                            }
                                                            set {
                                                                name = "pick_value"
                                                                value = row.who == said_to[i].v ? 0 : said_to[i].v
                                                            }
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                        box {
                                                            width = at == i ? 26 : 8
                                                            height = at == i ? 26 : 8
                                                            shape = "circle"
                                                            background = at == i ? "on_surface" : at > i ? "on_surface" : "on_surface_variant"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                row {
                                    fill_max_width = true
                                    arrangement = "space_between"
                                    align = "center"
                                    text {
                                        value = said_to[0].w
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    text {
                                        value = said_to[8].w
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                }
                            }
                            row {
                                shape = "rounded:16"
                                background = "surface_container"
                                padding_horizontal = 12
                                padding_vertical = 4
                                align = "center"
                                text {
                                    value = "Turns"
                                    style = "label_large"
                                    color = "on_surface_variant"
                                    weight = 1
                                }
                                text {
                                    value = row.new_bit == 2 ? "Yes" : row.new_bit == 1 ? "No" : "—"
                                    style = "title_medium"
                                    padding_end = 12
                                }
                                switch {
                                    checked = row.new_bit == 2
                                    on_change {
                                        set {
                                            name = "pick_field"
                                            value = "new_bit"
                                        }
                                        set {
                                            name = "pick_value"
                                            value = it ? 2 : 1
                                        }
                                        run {
                                            steps = "pick_line"
                                        }
                                    }
                                }
                            }
                        }
                        else {
                            # Each question is its own control, its kind chosen by the kind of answer, as on a synth's panel: a lever for a
                            # direction with a rest, a gauge knob for bad to good, a volume knob with buttons for an amount or a twist, a
                            # scale with named ends for how far something sits from the speaker, a switch for yes or no. Tap a place or drag; the chosen place again
                            # clears it.
                            column {
                                # One gap between every row, a step of Material's spacing scale.
                                spaced_by = 48
                                # The note is a small screen set into the panel, as a synth's notes box is: one size, the panel's own
                                # lettering, no name over it, and a long note scrolls inside it, so the controls never move. Tap it and type.
                                column {
                                    align = "center"
                                    spaced_by = 4
                                    box {
                                        fill_max_width = true
                                        height = 88
                                        shape = "rounded:6"
                                        background = "surface_container_high"
                                        text_field {
                                            value = note_typed
                                            filled = true
                                            bare = true
                                            placeholder = "Write a note on this line"
                                            style = "body_medium"
                                            fill_max_size = true
                                            # It takes what fits its slot and the queued address.
                                            on_change {
                                                if {
                                                    when = replace(bytes_text(record("note", { text = it }), 0, 256), chr(0), "") == it && len(url_encode(it)) <= 560
                                                    set {
                                                        name = "note_typed"
                                                        value = it
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                column {
                                    align = "center"
                                    spaced_by = 4
                                    text {
                                        value = "REACH"
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    for {
                                        over = [drag_field == "who" ? floor(drag_x * 9 / who_width) : find(said_to, "v", row.who)]
                                        as = "at"
                                        constraints {
                                            fill_max_width = true
                                            into = "who_width"
                                            box {
                                                fill_max_width = true
                                                height = 44
                                                content_align = "center"
                                                on_drag_start {
                                                    set {
                                                        name = "drag_field"
                                                        value = "who"
                                                    }
                                                    set {
                                                        name = "drag_x"
                                                        value = find(said_to, "v", row.who) < 0 ? 0 : (find(said_to, "v", row.who) + 0.5) * who_width / 9
                                                    }
                                                }
                                                on_drag {
                                                    set {
                                                        name = "drag_x"
                                                        value = max(0, min(who_width - 1, drag_x + delta_x))
                                                    }
                                                }
                                                on_drag_end {
                                                    set {
                                                        name = "pick_field"
                                                        value = "who"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = said_to[floor(drag_x * 9 / who_width)].v
                                                    }
                                                    if {
                                                        when = pick_value != lines[asked_id].who
                                                        run {
                                                            steps = "pick_line"
                                                        }
                                                    }
                                                    set {
                                                        name = "drag_field"
                                                        value = ""
                                                    }
                                                }
                                                box {
                                                    width = who_width * 8 / 9
                                                    height = 6
                                                    shape = "circle"
                                                    background = "outline_variant"
                                                }
                                                if {
                                                    when = at > 0
                                                    box {
                                                        width = at * who_width / 9
                                                        height = 6
                                                        shape = "circle"
                                                        background = "#D4537E"
                                                        offset_x = (at - 8) * who_width / 18
                                                    }
                                                }
                                                row {
                                                    for {
                                                        over = range(0, 9)
                                                        as = "i"
                                                        box {
                                                            width = who_width / 9
                                                            height = 44
                                                            content_align = "center"
                                                            indication = null
                                                            on_click {
                                                                set {
                                                                    name = "pick_field"
                                                                    value = "who"
                                                                }
                                                                set {
                                                                    name = "pick_value"
                                                                    value = row.who == said_to[i].v ? 0 : said_to[i].v
                                                                }
                                                                run {
                                                                    steps = "pick_line"
                                                                }
                                                            }
                                                            box {
                                                                width = at == i ? 26 : 8
                                                                height = at == i ? 26 : 8
                                                                shape = "circle"
                                                                background = at >= i ? "#D4537E" : "on_surface_variant"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        fill_max_width = true
                                        arrangement = "space_between"
                                        align = "center"
                                        text {
                                            value = "Near"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        text {
                                            value = "Far"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                                column {
                                    align = "center"
                                    spaced_by = 4
                                    text {
                                        value = "PULL"
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    for {
                                        over = [drag_field == "task_direction" ? floor(drag_x * 3 / task_direction_width) : find(wants, "v", get(row, "task_direction"))]
                                        as = "at"
                                        constraints {
                                            fill_max_width = true
                                            into = "task_direction_width"
                                            box {
                                                fill_max_width = true
                                                height = 44
                                                content_align = "center"
                                                on_drag_start {
                                                    set {
                                                        name = "drag_field"
                                                        value = "task_direction"
                                                    }
                                                    set {
                                                        name = "drag_x"
                                                        value = find(wants, "v", get(row, "task_direction")) < 0 ? task_direction_width / 2 : (find(wants, "v", get(row, "task_direction")) + 0.5) * task_direction_width / 3
                                                    }
                                                }
                                                on_drag {
                                                    set {
                                                        name = "drag_x"
                                                        value = max(0, min(task_direction_width - 1, drag_x + delta_x))
                                                    }
                                                }
                                                on_drag_end {
                                                    set {
                                                        name = "pick_field"
                                                        value = "task_direction"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = wants[floor(drag_x * 3 / task_direction_width)].v
                                                    }
                                                    if {
                                                        when = pick_value != get(lines[asked_id], "task_direction")
                                                        run {
                                                            steps = "pick_line"
                                                        }
                                                    }
                                                    set {
                                                        name = "drag_field"
                                                        value = ""
                                                    }
                                                }
                                                box {
                                                    fill_max_width = true
                                                    height = 6
                                                    shape = "circle"
                                                    background = "outline_variant"
                                                }
                                                box {
                                                    width = 2
                                                    height = 22
                                                    background = "on_surface_variant"
                                                }
                                                if {
                                                    when = at >= 0
                                                    box {
                                                        width = 26
                                                        height = 38
                                                        shape = "rounded:7"
                                                        background = "#7C6FE0"
                                                        offset_x = (at - 1) * task_direction_width / 3
                                                    }
                                                }
                                                row {
                                                    for {
                                                        over = range(0, 3)
                                                        as = "i"
                                                        box {
                                                            width = task_direction_width / 3
                                                            height = 44
                                                            indication = null
                                                            on_click {
                                                                set {
                                                                    name = "pick_field"
                                                                    value = "task_direction"
                                                                }
                                                                set {
                                                                    name = "pick_value"
                                                                    value = get(row, "task_direction") == wants[i].v ? 0 : wants[i].v
                                                                }
                                                                run {
                                                                    steps = "pick_line"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        fill_max_width = true
                                        arrangement = "space_between"
                                        text {
                                            value = "Apart"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        text {
                                            value = "Closer"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                                row {
                                    fill_max_width = true
                                    spaced_by = 12
                                    column {
                                        weight = 1
                                        align = "center"
                                        spaced_by = 4
                                        text {
                                            value = "WARMTH"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        for {
                                            over = [drag_field == "task_effect" ? floor(drag_x * 3 / task_effect_width) : find(ends, "v", get(row, "task_effect"))]
                                            as = "at"
                                            constraints {
                                                fill_max_width = true
                                                into = "task_effect_width"
                                                box {
                                                    fill_max_width = true
                                                    height = 96
                                                    content_align = "center"
                                                    on_drag_start {
                                                        set {
                                                            name = "drag_field"
                                                            value = "task_effect"
                                                        }
                                                        set {
                                                            name = "drag_x"
                                                            value = find(ends, "v", get(row, "task_effect")) < 0 ? task_effect_width / 2 : (find(ends, "v", get(row, "task_effect")) + 0.5) * task_effect_width / 3
                                                        }
                                                    }
                                                    on_drag {
                                                        set {
                                                            name = "drag_x"
                                                            value = max(0, min(task_effect_width - 1, drag_x + delta_x))
                                                        }
                                                    }
                                                    on_drag_end {
                                                        set {
                                                            name = "pick_field"
                                                            value = "task_effect"
                                                        }
                                                        set {
                                                            name = "pick_value"
                                                            value = ends[floor(drag_x * 3 / task_effect_width)].v
                                                        }
                                                        if {
                                                            when = pick_value != get(lines[asked_id], "task_effect")
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                        set {
                                                            name = "drag_field"
                                                            value = ""
                                                        }
                                                    }
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 150
                                                        sweep = 76
                                                        stroke = 7
                                                        color = "#E5484D"
                                                        alpha = at == 0 ? 1 : 0.3
                                                    }
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 232
                                                        sweep = 76
                                                        stroke = 7
                                                        color = "#9E9E9E"
                                                        alpha = at == 1 ? 1 : 0.3
                                                    }
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 314
                                                        sweep = 76
                                                        stroke = 7
                                                        color = "#4CAF7A"
                                                        alpha = at == 2 ? 1 : 0.3
                                                    }
                                                    box {
                                                        width = 50
                                                        height = 50
                                                        shape = "circle"
                                                        background = "surface"
                                                        border = 1
                                                        border_color = "outline_variant"
                                                    }
                                                    if {
                                                        when = at >= 0
                                                        column {
                                                            width = 50
                                                            height = 50
                                                            align = "center"
                                                            rotate = (at - 1) * 80
                                                            box {
                                                                width = 4
                                                                height = 20
                                                                shape = "circle"
                                                                background = at == 0 ? "#E5484D" : at == 1 ? "#9E9E9E" : "#4CAF7A"
                                                            }
                                                        }
                                                    }
                                                    row {
                                                        for {
                                                            over = range(0, 3)
                                                            as = "i"
                                                            box {
                                                                width = task_effect_width / 3
                                                                height = 96
                                                                indication = null
                                                                on_click {
                                                                    set {
                                                                        name = "pick_field"
                                                                        value = "task_effect"
                                                                    }
                                                                    set {
                                                                        name = "pick_value"
                                                                        value = get(row, "task_effect") == ends[i].v ? 0 : ends[i].v
                                                                    }
                                                                    run {
                                                                        steps = "pick_line"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        row {
                                            width = 141
                                            arrangement = "space_between"
                                            text {
                                                value = "Cold"
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                            text {
                                                value = "Warm"
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                        }
                                    }
                                    column {
                                        weight = 1
                                        align = "center"
                                        spaced_by = 4
                                        text {
                                            value = "GRAVITY"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        for {
                                            over = [drag_field == "obstacle" ? floor(drag_x * 6 / obstacle_width) : find(in_way, "v", get(row, "obstacle"))]
                                            as = "at"
                                            constraints {
                                                fill_max_width = true
                                                into = "obstacle_width"
                                                box {
                                                    fill_max_width = true
                                                    height = 96
                                                    content_align = "center"
                                                    on_drag_start {
                                                        set {
                                                            name = "drag_field"
                                                            value = "obstacle"
                                                        }
                                                        set {
                                                            name = "drag_x"
                                                            value = find(in_way, "v", get(row, "obstacle")) < 0 ? 0 : (find(in_way, "v", get(row, "obstacle")) + 0.5) * obstacle_width / 6
                                                        }
                                                    }
                                                    on_drag {
                                                        set {
                                                            name = "drag_x"
                                                            value = max(0, min(obstacle_width - 1, drag_x + delta_x))
                                                        }
                                                    }
                                                    on_drag_end {
                                                        set {
                                                            name = "pick_field"
                                                            value = "obstacle"
                                                        }
                                                        set {
                                                            name = "pick_value"
                                                            value = in_way[floor(drag_x * 6 / obstacle_width)].v
                                                        }
                                                        if {
                                                            when = pick_value != get(lines[asked_id], "obstacle")
                                                            run {
                                                                steps = "pick_line"
                                                            }
                                                        }
                                                        set {
                                                            name = "drag_field"
                                                            value = ""
                                                        }
                                                    }
                                                    arc {
                                                        width = 92
                                                        height = 92
                                                        start = 150
                                                        sweep = 240
                                                        stroke = 6
                                                        color = "outline_variant"
                                                    }
                                                    if {
                                                        when = at > 0
                                                        arc {
                                                            width = 92
                                                            height = 92
                                                            start = 150
                                                            sweep = at * 48.0
                                                            stroke = 6
                                                            color = "#D85A30"
                                                        }
                                                    }
                                                    box {
                                                        width = 50
                                                        height = 50
                                                        shape = "circle"
                                                        background = "surface"
                                                        border = 1
                                                        border_color = "outline_variant"
                                                    }
                                                    if {
                                                        when = at >= 0
                                                        column {
                                                            width = 50
                                                            height = 50
                                                            align = "center"
                                                            rotate = at * 48.0 - 120
                                                            box {
                                                                width = 4
                                                                height = 20
                                                                shape = "circle"
                                                                background = "#D85A30"
                                                            }
                                                        }
                                                    }
                                                    for {
                                                        over = range(0, 6)
                                                        as = "i"
                                                        box {
                                                            width = 26
                                                            height = 26
                                                            offset_x = in_way[i].x
                                                            offset_y = in_way[i].y
                                                            content_align = "center"
                                                            indication = null
                                                            on_click {
                                                                set {
                                                                    name = "pick_field"
                                                                    value = "obstacle"
                                                                }
                                                                set {
                                                                    name = "pick_value"
                                                                    value = get(row, "obstacle") == in_way[i].v ? 0 : in_way[i].v
                                                                }
                                                                run {
                                                                    steps = "pick_line"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        row {
                                            width = 141
                                            arrangement = "space_between"
                                            text {
                                                value = "Light"
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                            text {
                                                value = "Heavy"
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                            }
                                        }
                                    }
                                }
                                column {
                                    fill_max_width = true
                                    align = "center"
                                    spaced_by = 4
                                    text {
                                        value = "DEPTH"
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    # The pad, across the row as REACH and PULL are: the dot sits on the chosen answer's place. Down the middle, how much
                                    # of the meaning shows: More, Something else, Less, Hidden; the left side Opposite, the right side Straight. Drag the
                                    # dot anywhere and it snaps to the nearest place.
                                    for {
                                        over = [drag_field == "subtext" ? (abs(drag_x / pad_width - 0.5) > 0.23 ? (drag_x < pad_width / 2 ? 4 : 5) : drag_y < 38 ? 0 : drag_y < 72 ? 1 : drag_y < 96 ? 2 : 3) : find(pad_places, "v", get(row, "subtext"))]
                                        as = "at"
                                        constraints {
                                            fill_max_width = true
                                            into = "pad_width"
                                            box {
                                                fill_max_width = true
                                                height = 120
                                                shape = "rounded:16"
                                                background = "surface_container"
                                                content_align = "top_start"
                                                on_drag_start {
                                                    set {
                                                        name = "drag_field"
                                                        value = "subtext"
                                                    }
                                                    set {
                                                        name = "drag_x"
                                                        value = find(pad_places, "v", get(row, "subtext")) < 0 ? pad_width / 2 : pad_places[find(pad_places, "v", get(row, "subtext"))].fx * pad_width
                                                    }
                                                    set {
                                                        name = "drag_y"
                                                        value = find(pad_places, "v", get(row, "subtext")) < 0 ? 60 : pad_places[find(pad_places, "v", get(row, "subtext"))].y
                                                    }
                                                }
                                                on_drag {
                                                    set {
                                                        name = "drag_x"
                                                        value = max(0, min(pad_width - 1, drag_x + delta_x))
                                                    }
                                                    set {
                                                        name = "drag_y"
                                                        value = max(0, min(119, drag_y + delta_y))
                                                    }
                                                }
                                                on_drag_end {
                                                    set {
                                                        name = "pick_field"
                                                        value = "subtext"
                                                    }
                                                    set {
                                                        name = "pick_value"
                                                        value = pad_places[at].v
                                                    }
                                                    if {
                                                        when = pick_value != get(lines[asked_id], "subtext")
                                                        run {
                                                            steps = "pick_line"
                                                        }
                                                    }
                                                    set {
                                                        name = "drag_field"
                                                        value = ""
                                                    }
                                                }
                                                box {
                                                    width = 1
                                                    height = 120
                                                    offset_x = pad_width / 2
                                                    background = "outline_variant"
                                                }
                                                box {
                                                    fill_max_width = true
                                                    height = 1
                                                    offset_y = 60
                                                    background = "outline_variant"
                                                }
                                                if {
                                                    when = at >= 0
                                                    box {
                                                        width = 26
                                                        height = 26
                                                        offset_x = (drag_field == "subtext" ? drag_x : pad_places[at].fx * pad_width) - 13
                                                        offset_y = (drag_field == "subtext" ? drag_y : pad_places[at].y) - 13
                                                        shape = "circle"
                                                        background = "on_surface"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        fill_max_width = true
                                        arrangement = "space_between"
                                        text {
                                            value = "−"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                        text {
                                            value = "+"
                                            style = "label_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                                row {
                                    align = "center"
                                    text {
                                        value = "TWIST"
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                        weight = 1
                                    }
                                    switch {
                                        checked = row.new_bit == 2
                                        checked_track_color = "#C98A1B"
                                        on_change {
                                            set {
                                                name = "pick_field"
                                                value = "new_bit"
                                            }
                                            set {
                                                name = "pick_value"
                                                value = it ? 2 : 1
                                            }
                                            run {
                                                steps = "pick_line"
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
