screen "lyrics/write" {
    # Opened from a row or the plus button, which carry the same shared name as this page: the row stretches into the
    # page and back into the row, Material's container transform; the list stays beneath while it does.
    transition {
        motion_scheme = "expressive"
        fade_animation_spec = "default_effects_spec"
        enter = "fade_in"
        exit = []
        pop_enter = []
        pop_exit = "fade_out"
    }
    seed = "#4E453F"
    # The colour the screens sit on while they move: this page's background.
    backdrop = "background"
    style = theme
    # The page colours the reader chose, kept on the device: grey, or black and white.
    state "theme" {
        value = "neutral"
        local = true
        key = "lyrics.theme"
    }
    arg "writing" {}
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
    record "section" {
        size = 8
        job = number(0, 1)
        stability = number(1, 1)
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
    record "part" {
        size = 80
        language = number(0, 4)
        text = text(24, 56)
    }
    record "phrase" {
        size = 16
        first_part = number(0, 2)
        last_part = number(2, 2)
        language = number(4, 4)
        removed = number(8, 1)
    }
    # A line's note, as blob/writing.rs lays it out: slot k of a writing's notes is line k's.
    record "note" {
        size = 256
        text = text(0, 256)
    }
    record "word" {
        size = 192
        id = number(64, 8)
        text = text(72, 56)
        language = number(128, 4)
    }
    record "language" {
        size = 256
        id = number(64, 8)
        tag = text(72, 16)
        english = text(128, 64)
        own = text(192, 64)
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
    state "all_writings" {
        value = []
    }
    state "held_rows" {
        value = []
    }
    # This writing and what is inside it, each in slot order; its languages, first used first. The rest hold the
    # steps' working values.
    state "writings" {
        value = []
    }
    state "sections" {
        value = []
    }
    state "lines" {
        value = []
    }
    state "parts" {
        value = []
    }
    state "phrases" {
        value = []
    }
    # Each line's note, and the notes a save builds: the rows, and their texts for the ones sent again.
    state "notes" {
        value = []
    }
    state "built_notes" {
        value = []
    }
    state "built_note_texts" {
        value = []
    }
    state "song_languages" {
        value = []
    }
    state "one" {
        value = []
    }
    state "word_languages" {
        value = []
    }
    state "made_word" {
        value = []
    }
    state "made_line" {
        value = []
    }
    state "made_part" {
        value = []
    }
    state "made_section" {
        value = []
    }
    state "made_phrase" {
        value = []
    }
    state "blocks" {
        value = []
    }
    state "typed_lines" {
        value = []
    }
    state "used" {
        value = []
    }
    state "spellings" {
        value = []
    }
    state "old_spellings" {
        value = []
    }
    state "old_languages" {
        value = []
    }
    state "old_phrases" {
        value = []
    }
    state "zeros" {
        value = []
    }
    state "longest" {
        value = []
    }
    state "kept_from" {
        value = []
    }
    state "in_phrase" {
        value = []
    }
    state "tags" {
        value = []
    }
    state "sense_names" {
        value = []
    }
    state "first_part" {
        value = 0
    }
    state "line_size" {
        value = 0
    }
    state "new_place" {
        value = 0
    }
    state "new_parts" {
        value = 0
    }
    state "line_first" {
        value = 0
    }
    state "same_text" {
        value = 0
    }
    state "spot" {
        value = 0
    }
    state "old_first" {
        value = 0
    }
    state "old_size" {
        value = 0
    }
    state "main_language" {
        value = 0
    }
    state "line_language" {
        value = 0
    }
    state "most" {
        value = 0
    }
    state "times" {
        value = 0
    }
    state "senses_all" {
        value = 0
    }
    state "jobs_all" {
        value = 0
    }
    state "stability_all" {
        value = 0
    }
    state "walk_new" {
        value = 0
    }
    state "walk_old" {
        value = 0
    }
    state "before" {
        value = 0
    }
    state "after" {
        value = 0
    }
    state "start" {
        value = 0
    }
    state "end" {
        value = 0
    }
    state "asked_id" {
        value = 0
    }
    state "step" {
        value = 0
    }
    state "held_line" {
        value = 0
    }
    state "held_word" {
        value = 0
    }
    state "held_last" {
        value = 0
    }
    state "sliding_line" {
        value = 0
    }
    state "held_x" {
        value = 0
    }
    state "held_y" {
        value = 0
    }
    state "section_text" {
        value = ""
    }
    state "typed_line" {
        value = ""
    }
    state "out" {
        value = ""
    }
    state "phrase_text" {
        value = ""
    }
    state "typed" {
        value = ""
    }
    # What the last save saved, when the last key was typed, and whether the editor is closing: the autosave's own.
    state "saved_text" {
        value = ""
    }
    state "typed_at" {
        value = 0
    }
    state "closing" {
        value = false
    }
    state "picked" {
        value = ""
    }
    state "asking" {
        value = ""
    }
    state "asked_text" {
        value = ""
    }
    state "line_text" {
        value = ""
    }
    state "underline_text" {
        value = ""
    }
    state "loaded" {
        value = false
    }
    state "too_long" {
        value = false
    }
    state "whole" {
        value = false
    }
    state "editing" {
        value = false
    }
    state "bits" {
        value = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768]
    }
    # Whether the tip about holding a word was closed or used: shown once, then never again, kept on the device.
    state "tip_seen" {
        value = false
        local = true
    }
    state "jobs" {
        value = ["Intro", "Verse", "Pre-chorus", "Chorus", "Post-chorus", "Bridge", "Instrumental", "Outro"]
    }
    # One question at a time, in plain words; field is the row's field the answer is kept in.
    # Each question's route is the ROUTE_ const in blob/log.rs of the field it fills, so a log row can say which question it was.
    state "line_questions" {
        value = [
            { field = "task_direction", route = 33, question = "What does the speaker want here?", answers = ["To pull them closer", "To push them away", "To keep things as they are"] },
            { field = "task_effect", route = 34, question = "Is that meant to help them, use them or hurt them?", answers = ["Help them", "Use them", "Hurt them"] },
            { field = "subtext", route = 36, question = "Does it mean more than it says?", answers = ["It means just what it says", "It means more", "It means less", "It means the opposite", "It means something else", "It's hiding something"] },
            { field = "obstacle", route = 35, question = "What stands in the way?", answers = ["Nothing", "The speaker themself", "Another person", "Society", "Nature", "Fate"] },
            { field = "new_bit", route = 32, question = "Does the speaker want something new from this line?", answers = ["No, same as before", "Yes, it turns here"] },
            { field = "who", route = 37, question = "Who is this line said to?", answers = ["Themself", "A lover", "Family", "A friend", "An enemy", "A stranger", "A group", "A higher power", "A thing"] },
        ]
    }
    state "section_questions" {
        value = [
            { field = "job", route = 29, question = "What part of the song is this?", answers = ["Intro", "Verse", "Pre-chorus", "Chorus", "Post-chorus", "Bridge", "Instrumental", "Outro"] },
            { field = "stability", route = 30, question = "Should it feel settled or restless?", answers = ["Settled", "Restless"] },
        ]
    }
    state "writing_questions" {
        value = [
            { field = "point_of_view", route = 12, question = "Who is speaking?", answers = ["I", "You", "He, she or they", "I, straight to you", "It changes"] },
            { field = "who", route = 13, question = "Who is it said to?", answers = ["Themself", "A lover", "Family", "A friend", "An enemy", "A stranger", "A group", "A higher power", "A thing"] },
            { field = "want_direction", route = 16, question = "Across the whole song, what does the speaker want?", answers = ["To pull them closer", "To push them away", "To keep things as they are"] },
            { field = "want_effect", route = 17, question = "Is that meant to help, use or hurt?", answers = ["Help", "Use", "Hurt"] },
            { field = "tone", route = 21, question = "How should it feel?", answers = ["Joy", "Trust", "Fear", "Surprise", "Sadness", "Disgust", "Anger", "Anticipation", "Calm"] },
            { field = "when", route = 14, question = "When does it happen?", answers = ["In the past", "Now", "In the future", "Any time"] },
            { field = "place", route = 15, question = "Where does it happen?", answers = ["At home", "Out in public", "In nature", "On the move", "Somewhere imagined", "Nowhere in particular"] },
            { field = "audience", route = 18, question = "Who is it for?", answers = ["Just me", "One person", "People I know", "Everyone"] },
            { field = "insight", route = 19, question = "What do they already know of this?", answers = ["They've lived it", "They fear it", "They want it", "They deny it", "They've never known it"] },
            { field = "response", route = 20, question = "What should they do after hearing it?", answers = ["Think", "Feel", "Act"] },
        ]
    }

    state "senses" {
        value = [{ name = "Sight", bit = 1 }, { name = "Sound", bit = 2 }, { name = "Smell", bit = 4 }, { name = "Taste", bit = 8 }, { name = "Touch", bit = 16 }]
    }

    # Set when another device's change made this screen reload itself, kept across the reload; the screen says so
    # when it opens again and clears it.
    state "reloaded" {
        value = false
        local = true
        key = "lyrics.reloaded"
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
        call {
            name = "table.read"
            table = "api.lyrics.writings"
            as = "writing"
            row = writing
            into = "writings"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.sections"
            as = "section"
            into = "sections"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.lines"
            as = "line"
            into = "lines"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.parts"
            as = "part"
            into = "parts"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings.${writing}.phrases"
            as = "phrase"
            into = "phrases"
        }
        set {
            name = "song_languages"
            value = []
        }
        for {
            over = parts
            as = "part"
            if {
                when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(song_languages, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
                call {
                    name = "table.read"
                    table = "api.lyrics.languages"
                    as = "language"
                    into = "all_languages"
                }
                set {
                    name = "one"
                    value = find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language)) >= 0 ? [all_languages[find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language))]] : []
                }
                set {
                    name = "song_languages"
                    value = append(song_languages, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                }
            }
        }
        set {
            name = "song_languages"
            value = reverse(sort_by(song_languages, "count"))
        }
        set {
            name = "loaded"
            value = true
        }
        set {
            name = "editing"
            value = size(lines) == 0
        }
        # Logged as EVENT_SCREEN_OPENED (100). 
        call {
            name = "table.append"
            table = "api.lyrics.logs"
            body = record("log", { sent = now(), event = 100, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0, count = size(lines) })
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
                                    body = record("log", { sent = now(), event = 109, level = 13, status = 412, screen = 2, writing = queued_writing[0].id })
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

    # The save: the text as it stands becomes the writing's sections, lines, words and phrases, on this device and
    # queued for the server, from the first row that changed. It runs while the writer types (autosave) and before
    # the editor closes, one at a time.
    steps "save" {
        set {
            name = "saving_text"
            value = typed
        }
        set {
            name = "blocks"
            value = []
        }
        for {
            over = split(replace(replace(saving_text, "\r\n", "\n"), "\t", " "), "\n\n")
            as = "typed_block"
            set {
                name = "typed_lines"
                value = []
            }
            for {
                over = split(typed_block, "\n")
                as = "typed_line"
                if {
                    when = trim(typed_line) != ""
                    set {
                        name = "typed_lines"
                        value = append(typed_lines, trim(typed_line))
                    }
                }
            }
            if {
                when = size(typed_lines) > 0
                set {
                    name = "blocks"
                    value = append(blocks, typed_lines)
                }
            }
        }
        set {
            name = "too_long"
            value = false
        }
        for {
            over = blocks
            as = "typed_block"
            for {
                over = typed_block
                as = "typed_line"
                for {
                    over = split(typed_line, " ")
                    as = "spelled"
                    if {
                        when = replace(bytes_text(record("part", { text = spelled }), 24, 80), chr(0), "") != spelled
                        set {
                            name = "too_long"
                            value = true
                        }
                    }
                }
            }
        }
        if {
            when = !too_long
            set {
                name = "used"
                value = []
            }
            for {
                over = lines
                as = "line"
                set {
                    name = "used"
                    value = append(used, false)
                }
            }
            set {
                name = "new_place"
                value = 0
            }
            set {
                name = "new_parts"
                value = 0
            }
            # The rows this text makes, built in memory: what differs from the rows kept is written and sent after.
            set {
                name = "built_sections"
                value = []
            }
            set {
                name = "built_lines"
                value = []
            }
            set {
                name = "built_parts"
                value = []
            }
            set {
                name = "built_phrases"
                value = []
            }
            set {
                name = "built_words"
                value = []
            }
            # The notes as the device holds them now: the line page writes them.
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
            set {
                name = "built_note_texts"
                value = []
            }
            for {
                over = range(0, size(blocks))
                as = "b"
                set {
                    name = "built_sections"
                    value = append(built_sections, record("section", { job = b < size(sections) ? sections[b].job : 0, stability = b < size(sections) ? sections[b].stability : 0 }))
                }
                for {
                    over = range(0, size(blocks[b]))
                    as = "li"
                    set {
                        name = "typed_line"
                        value = blocks[b][li]
                    }
                    set {
                        name = "same_text"
                        value = -1
                    }
                    for {
                        over = range(0, size(lines))
                        as = "p"
                        if {
                            when = same_text == -1 && !used[p] && lines[p].text == typed_line
                            set {
                                name = "same_text"
                                value = p
                            }
                        }
                    }
                    set {
                        name = "spot"
                        value = same_text != -1 ? same_text : new_place < size(lines) && !used[new_place] ? new_place : -1
                    }
                    set {
                        name = "new_place"
                        value = new_place + 1
                    }
                    if {
                        when = spot != -1
                        set {
                            name = "used"
                            value = set_at(used, spot, true)
                        }
                    }
                    set {
                        name = "old_spellings"
                        value = []
                    }
                    set {
                        name = "old_languages"
                        value = []
                    }
                    set {
                        name = "old_phrases"
                        value = []
                    }
                    if {
                        when = spot != -1
                        set {
                            name = "old_first"
                            value = lines[spot].first_part
                        }
                        set {
                            name = "old_size"
                            value = lines[spot].parts
                        }
                        for {
                            over = range(0, old_size)
                            as = "k"
                            set {
                                name = "old_spellings"
                                value = append(old_spellings, parts[old_first + k].text)
                            }
                            set {
                                name = "old_languages"
                                value = append(old_languages, parts[old_first + k].language)
                            }
                        }
                        for {
                            over = range(0, size(phrases))
                            as = "pi"
                            if {
                                when = phrases[pi].removed == 0 && phrases[pi].first_part >= old_first && phrases[pi].first_part < old_first + old_size && phrases[pi].last_part >= old_first && phrases[pi].last_part < old_first + old_size
                                set {
                                    name = "old_phrases"
                                    value = append(old_phrases, { first = phrases[pi].first_part - old_first, last = phrases[pi].last_part - old_first, language = phrases[pi].language })
                                }
                            }
                        }
                    }
                    set {
                        name = "main_language"
                        value = 0
                    }
                    set {
                        name = "spellings"
                        value = []
                    }
                    for {
                        over = split(typed_line, " ")
                        as = "spelled"
                        if {
                            when = spelled != ""
                            set {
                                name = "spellings"
                                value = append(spellings, spelled)
                            }
                        }
                    }
                    set {
                        name = "line_first"
                        value = new_parts
                    }
                    set {
                        name = "zeros"
                        value = []
                    }
                    for {
                        over = range(0, size(old_spellings) + 1)
                        as = "k"
                        set {
                            name = "zeros"
                            value = append(zeros, 0)
                        }
                    }
                    set {
                        name = "longest"
                        value = []
                    }
                    for {
                        over = range(0, size(spellings) + 1)
                        as = "k"
                        set {
                            name = "longest"
                            value = append(longest, zeros)
                        }
                    }
                    for {
                        over = reverse(range(0, size(spellings)))
                        as = "ni"
                        for {
                            over = reverse(range(0, size(old_spellings)))
                            as = "oi"
                            set {
                                name = "longest"
                                value = set_at(longest, ni, set_at(longest[ni], oi, spellings[ni] == old_spellings[oi] ? longest[ni + 1][oi + 1] + 1 : max(longest[ni + 1][oi], longest[ni][oi + 1])))
                            }
                        }
                    }
                    set {
                        name = "kept_from"
                        value = []
                    }
                    for {
                        over = spellings
                        as = "k"
                        set {
                            name = "kept_from"
                            value = append(kept_from, -1)
                        }
                    }
                    set {
                        name = "walk_new"
                        value = 0
                    }
                    set {
                        name = "walk_old"
                        value = 0
                    }
                    for {
                        over = range(0, size(spellings) + size(old_spellings))
                        as = "k"
                        if {
                            when = walk_new < size(spellings) && walk_old < size(old_spellings)
                            if {
                                when = spellings[walk_new] == old_spellings[walk_old]
                                set {
                                    name = "kept_from"
                                    value = set_at(kept_from, walk_new, walk_old)
                                }
                                set {
                                    name = "walk_new"
                                    value = walk_new + 1
                                }
                                set {
                                    name = "walk_old"
                                    value = walk_old + 1
                                }
                                else {
                                    if {
                                        when = longest[walk_new + 1][walk_old] >= longest[walk_new][walk_old + 1]
                                        set {
                                            name = "walk_new"
                                            value = walk_new + 1
                                        }
                                        else {
                                            set {
                                                name = "walk_old"
                                                value = walk_old + 1
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    set {
                        name = "in_phrase"
                        value = []
                    }
                    for {
                        over = spellings
                        as = "k"
                        set {
                            name = "in_phrase"
                            value = append(in_phrase, -1)
                        }
                    }
                    for {
                        over = range(0, size(spellings))
                        as = "wi"
                        if {
                            when = kept_from[wi] == -1
                            set {
                                name = "before"
                                value = -1
                            }
                            for {
                                over = range(0, wi)
                                as = "k"
                                if {
                                    when = kept_from[k] != -1
                                    set {
                                        name = "before"
                                        value = kept_from[k]
                                    }
                                }
                            }
                            set {
                                name = "after"
                                value = -1
                            }
                            for {
                                over = reverse(range(wi + 1, size(spellings)))
                                as = "k"
                                if {
                                    when = kept_from[k] != -1
                                    set {
                                        name = "after"
                                        value = kept_from[k]
                                    }
                                }
                            }
                            for {
                                over = range(0, size(old_phrases))
                                as = "pi"
                                if {
                                    when = in_phrase[wi] == -1 && before != -1 && after != -1 && before >= old_phrases[pi].first && before <= old_phrases[pi].last && after >= old_phrases[pi].first && after <= old_phrases[pi].last
                                    set {
                                        name = "in_phrase"
                                        value = set_at(in_phrase, wi, pi)
                                    }
                                }
                            }
                        }
                    }
                    set {
                        name = "word_languages"
                        value = []
                    }
                    for {
                        over = range(0, size(spellings))
                        as = "wi"
                        set {
                            name = "word_languages"
                            value = append(word_languages, kept_from[wi] != -1 ? old_languages[kept_from[wi]] : in_phrase[wi] != -1 ? old_phrases[in_phrase[wi]].language : main_language)
                        }
                    }
                    set {
                        name = "line_language"
                        value = 0
                    }
                    set {
                        name = "most"
                        value = 0
                    }
                    for {
                        over = range(0, size(spellings))
                        as = "wi"
                        set {
                            name = "times"
                            value = 0
                        }
                        for {
                            over = range(0, size(spellings))
                            as = "j"
                            if {
                                when = (word_languages[j] != 0 ? word_languages[j] : writings[0].language) == (word_languages[wi] != 0 ? word_languages[wi] : writings[0].language)
                                set {
                                    name = "times"
                                    value = times + 1
                                }
                            }
                        }
                        if {
                            when = times > most
                            set {
                                name = "most"
                                value = times
                            }
                            set {
                                name = "line_language"
                                value = (word_languages[wi] != 0 ? word_languages[wi] : writings[0].language)
                            }
                        }
                    }
                    set {
                        name = "underline_text"
                        value = ""
                    }
                    for {
                        over = range(0, size(spellings))
                        as = "wi"
                        if {
                            when = (word_languages[wi] != 0 ? word_languages[wi] : writings[0].language) != 0 && (word_languages[wi] != 0 ? word_languages[wi] : writings[0].language) != line_language
                            set {
                                name = "underline_text"
                                value = underline_text == "" ? str(wi) : "${underline_text} ${wi}"
                            }
                        }
                    }
                    if {
                        when = same_text != -1
                        set {
                            name = "built_lines"
                            value = append(built_lines, record("line", { section = b, first_part = line_first, parts = size(spellings), text = typed_line, language = line_language, underline = underline_text, senses = lines[same_text].senses, new_bit = lines[same_text].new_bit, task_direction = lines[same_text].task_direction, task_effect = lines[same_text].task_effect, obstacle = lines[same_text].obstacle, subtext = lines[same_text].subtext, who = lines[same_text].who }))
                        }
                        else {
                            set {
                                name = "built_lines"
                                value = append(built_lines, record("line", { section = b, first_part = line_first, parts = size(spellings), text = typed_line, language = line_language, underline = underline_text }))
                            }
                        }
                    }
                    # The line's note goes with its text, as its answers do.
                    set {
                        name = "built_note_texts"
                        value = append(built_note_texts, same_text != -1 && same_text < size(notes) ? notes[same_text].text : "")
                    }
                    set {
                        name = "built_notes"
                        value = append(built_notes, record("note", { text = built_note_texts[size(built_note_texts) - 1] }))
                    }
                    for {
                        over = range(0, size(spellings))
                        as = "wi"
                        set {
                            name = "built_words"
                            value = append(built_words, record("word", { text = spellings[wi], language = word_languages[wi] }))
                        }
                        set {
                            name = "built_parts"
                            value = append(built_parts, spot != -1 && kept_from[wi] != -1 ? bytes_slice(parts, (old_first + kept_from[wi]) * 80, 80) : record("part", { text = spellings[wi], language = word_languages[wi] }))
                        }
                    }
                    set {
                        name = "new_parts"
                        value = new_parts + size(spellings)
                    }
                    for {
                        over = range(0, size(old_phrases))
                        as = "pi"
                        set {
                            name = "start"
                            value = index_of(kept_from, old_phrases[pi].first)
                        }
                        set {
                            name = "end"
                            value = index_of(kept_from, old_phrases[pi].last)
                        }
                        if {
                            when = start != -1 && end != -1 && start <= end
                            set {
                                name = "whole"
                                value = true
                            }
                            for {
                                over = range(start, end + 1)
                                as = "wi"
                                if {
                                    when = kept_from[wi] != -1 ? kept_from[wi] < old_phrases[pi].first || kept_from[wi] > old_phrases[pi].last : in_phrase[wi] != pi
                                    set {
                                        name = "whole"
                                        value = false
                                    }
                                }
                            }
                            if {
                                when = whole
                                set {
                                    name = "built_phrases"
                                    value = append(built_phrases, record("phrase", { first_part = line_first + start, last_part = line_first + end, language = old_phrases[pi].language }))
                                }
                            }
                        }
                    }
                }
            }
            # Each of the four lists is compared with the one kept, row by row from the first: the rows before the first
            # difference are left alone, on this device and on the server (incremental sync, as an editor sends only the
            # changed range). The server's list is cut to those rows, then the rest is added.
            set {
                name = "queued_rows"
                value = []
            }
            set {
                name = "cuts"
                value = {}
            }
            for {
                over = [{ name = "phrases", size = 16, built = bytes_join(built_phrases), held = phrases }, { name = "parts", size = 80, built = bytes_join(built_parts), held = parts }, { name = "lines", size = 256, built = bytes_join(built_lines), held = lines }, { name = "sections", size = 8, built = bytes_join(built_sections), held = sections }]
                as = "t"
                set {
                    name = "same_rows"
                    value = 0
                }
                set {
                    name = "differs"
                    value = false
                }
                for {
                    over = range(0, min(size(t.held), bytes_len(t.built) / t.size))
                    as = "ri"
                    if {
                        when = !differs
                        if {
                            when = base64(bytes_slice(t.built, ri * t.size, t.size)) == base64(bytes_slice(t.held, ri * t.size, t.size))
                            set {
                                name = "same_rows"
                                value = ri + 1
                            }
                            else {
                                set {
                                    name = "differs"
                                    value = true
                                }
                            }
                        }
                    }
                }
                set {
                    name = "cuts"
                    value = put(cuts, t.name, same_rows)
                }
                # A list that changed is cut on the server to the rows left alone before anything is added, so the
                # server's count is set outright and never assumed: rows it holds beyond them are gone first.
                if {
                    when = same_rows < size(t.held) || bytes_len(t.built) / t.size != size(t.held)
                    set {
                        name = "queued_rows"
                        value = append(queued_rows, record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/${t.name}?value=${same_rows}", writing = writing }))
                    }
                    call {
                        name = "table.set"
                        table = "api.lyrics.writings.${writing}.${t.name}"
                        body = t.built
                    }
                }
            }
            # The words of the changed parts join the device's word list in one write, and are queued.
            if {
                when = size(built_words) > get(cuts, "parts")
                call {
                    name = "table.size"
                    table = "api.lyrics.words"
                    into = "words_bytes"
                }
                call {
                    name = "table.append"
                    table = "api.lyrics.words"
                    body = bytes_slice(bytes_join(built_words), get(cuts, "parts") * 192, (size(built_words) - get(cuts, "parts")) * 192)
                }
                for {
                    over = range(get(cuts, "parts"), size(built_words))
                    as = "wi"
                    set {
                        name = "queued_rows"
                        value = append(queued_rows, record("queued", { method = "POST", url = "${api_url()}/api/lyrics/words", table = "api.lyrics.words", row = words_bytes / 192 + wi - get(cuts, "parts"), row_size = 192 }))
                    }
                }
            }
            for {
                over = [{ name = "sections", size = 8, rows = size(built_sections) }, { name = "lines", size = 256, rows = size(built_lines) }, { name = "parts", size = 80, rows = size(built_parts) }, { name = "phrases", size = 16, rows = size(built_phrases) }]
                as = "t"
                for {
                    over = range(get(cuts, t.name), t.rows)
                    as = "ri"
                    set {
                        name = "queued_rows"
                        value = append(queued_rows, record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings/{id}/${t.name}", table = "api.lyrics.writings.${writing}.${t.name}", row = ri, row_size = t.size, writing = writing }))
                    }
                }
            }
            # Each line's note is kept beside the lines, slot for slot. The server drops the notes of the lines it is cut
            # back to, so those are sent again after their lines.
            call {
                name = "table.set"
                table = "api.lyrics.writings.${writing}.notes"
                body = bytes_join(built_notes)
            }
            for {
                over = range(get(cuts, "lines"), size(built_note_texts))
                as = "ri"
                if {
                    when = built_note_texts[ri] != ""
                    set {
                        name = "queued_rows"
                        value = append(queued_rows, record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${ri}/note?value=${url_encode(built_note_texts[ri])}", writing = writing }))
                    }
                }
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings"
                as = "writing"
                row = writing
                into = "writings"
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings.${writing}.sections"
                as = "section"
                into = "sections"
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings.${writing}.lines"
                as = "line"
                into = "lines"
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings.${writing}.parts"
                as = "part"
                into = "parts"
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings.${writing}.phrases"
                as = "phrase"
                into = "phrases"
            }
            set {
                name = "song_languages"
                value = []
            }
            for {
                over = parts
                as = "part"
                if {
                    when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(song_languages, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
                    call {
                        name = "table.read"
                        table = "api.lyrics.languages"
                        as = "language"
                        into = "all_languages"
                    }
                    set {
                        name = "one"
                        value = find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language)) >= 0 ? [all_languages[find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language))]] : []
                    }
                    set {
                        name = "song_languages"
                        value = append(song_languages, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                    }
                }
            }
            set {
                name = "song_languages"
                value = reverse(sort_by(song_languages, "count"))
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
            if {
                when = size(writings) > 0 && writings[0].senses != senses_all
                call {
                    name = "table.write"
                    table = "api.lyrics.writings"
                    as = "writing"
                    row = writing
                    set = { senses = senses_all }
                }
                set {
                    name = "queued_rows"
                    value = append(queued_rows, record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/senses?value=${url_encode(senses_all)}", writing = writing }))
                }
            }
            if {
                when = size(writings) > 0 && writings[0].jobs != jobs_all
                call {
                    name = "table.write"
                    table = "api.lyrics.writings"
                    as = "writing"
                    row = writing
                    set = { jobs = jobs_all }
                }
                set {
                    name = "queued_rows"
                    value = append(queued_rows, record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/jobs?value=${url_encode(jobs_all)}", writing = writing }))
                }
            }
            if {
                when = size(writings) > 0 && writings[0].stability != stability_all
                call {
                    name = "table.write"
                    table = "api.lyrics.writings"
                    as = "writing"
                    row = writing
                    set = { stability = stability_all }
                }
                set {
                    name = "queued_rows"
                    value = append(queued_rows, record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/stability?value=${url_encode(stability_all)}", writing = writing }))
                }
            }
            # What the list shows of this writing, kept on this device's row as the server keeps it on its own:
            # how many sections and lines, and the first two lines.
            if {
                when = size(writings) > 0 && (writings[0].sections != size(sections) || writings[0].lines != size(lines) || writings[0].first_line != (size(lines) > 0 ? lines[0].text : "") || writings[0].second_line != (size(lines) > 1 ? lines[1].text : ""))
                call {
                    name = "table.write"
                    table = "api.lyrics.writings"
                    as = "writing"
                    row = writing
                    set = { sections = size(sections), lines = size(lines), first_line = size(lines) > 0 ? lines[0].text : "", second_line = size(lines) > 1 ? lines[1].text : "" }
                }
            }
            call {
                name = "table.read"
                table = "api.lyrics.writings"
                as = "writing"
                row = writing
                into = "writings"
            }
            # Everything this save changed reaches the to-send list in one write, so the sender sees all of it or none.
            if {
                when = size(queued_rows) > 0
                call {
                    name = "table.append"
                    table = "api.lyrics.queue"
                    body = bytes_join(queued_rows)
                }
                launch {
                    name = "send"
                    steps = "send"
                }
            }
        }
        set {
            name = "saved_text"
            value = saving_text
        }
    }

    # Autosave, debounced: the save runs once a second has passed since the last key, and again while what is
    # typed is not what was saved. Closing the editor does not wait the second.
    steps "autosave" {
        while {
            when = saved_text != typed
            while {
                when = !closing && now() - typed_at < 1000
                wait {
                    millis = 100
                }
            }
            run {
                steps = "save"
            }
        }
    }

    scaffold {
        shared_bounds = "writing_${writing}"
        resize_mode = "remeasure_to_bounds"
        fill_max_size = true
        wrap_content_width = "center"
        width_in_max = "expanded"
        fill_max_width = true
        top_app_bar {
            title = loaded && size(writings) > 0 ? writings[0].title : ""
            back = true
            # One back button across the pages: it stays in its place while a page slides.
            back_shared_bounds = "back"
            actions {
                if {
                    when = editing
                    icon_button {
                        icon = "Check"
                        description = "Finish writing"
                        on_click {
                            # The tick closes the editor. What is typed is saved first, without the autosave's wait.
                            set {
                                name = "closing"
                                value = true
                            }
                            while {
                                when = saved_text != typed && error == ""
                                launch {
                                    name = "autosave"
                                    steps = "autosave"
                                }
                                wait {
                                    millis = 50
                                }
                            }
                            set {
                                name = "closing"
                                value = false
                            }
                            if {
                                when = too_long
                                snackbar {
                                    text = "A word is longer than 56 bytes."
                                }
                                # Logged as EVENT_WORD_TOO_LONG (110), a warning (13). 
                                call {
                                    name = "table.append"
                                    table = "api.lyrics.logs"
                                    body = record("log", { sent = now(), event = 110, level = 13, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0 })
                                }
                                launch {
                                    name = "send_logs"
                                    steps = "send_logs"
                                }
                                else {
                                    set {
                                        name = "editing"
                                        value = false
                                    }
                                    # Logged as EVENT_WRITING_FINISHED (103). 
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.logs"
                                        body = record("log", { sent = now(), event = 103, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0, count = size(lines) })
                                    }
                                    launch {
                                        name = "send_logs"
                                        steps = "send_logs"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        # Material's floating toolbar: along the bottom on a window narrower than the library's expanded width, down
        # the end edge on one that wide. It leaves while the text is edited and while the content scrolls up, and the
        # page's messages stay clear of it.
        horizontal_floating_toolbar {
            when = !editing && !is_width_at_least_breakpoint(width_dp_expanded_lower_bound())
            expanded = true
            align = "bottom_center"
            offset_y = 0 - floating_toolbar_screen_offset()
            scroll_behavior = "exit_always"
            exit_direction = "bottom"
            if {
                when = !editing
                icon_button {
                    icon = "Schedule"
                    description = "Time the words to a sound"
                    on_click {
                        navigate {
                            screen = "lyrics/time"
                            a = writing
                        }
                    }
                }
            }
            if {
                when = !editing
                icon_button {
                    icon = "Edit"
                    description = "Edit the words"
                    on_click {
                        set {
                            name = "typed"
                            value = ""
                        }
                        for {
                            over = range(0, size(sections))
                            as = "si"
                            set {
                                name = "section_text"
                                value = ""
                            }
                            for {
                                over = lines
                                as = "line"
                                if {
                                    when = line.section == si
                                    set {
                                        name = "section_text"
                                        value = section_text == "" ? line.text : "${section_text}\n${line.text}"
                                    }
                                }
                            }
                            set {
                                name = "typed"
                                value = typed == "" ? section_text : "${typed}\n\n${section_text}"
                            }
                        }
                        set {
                            name = "editing"
                            value = true
                        }
                    }
                }
                icon_button {
                    icon = "AutoAwesome"
                    description = "About the whole song"
                    on_click {
                        set {
                            name = "asking"
                            value = "writing"
                        }
                        set {
                            name = "asked_id"
                            value = 0
                        }
                        set {
                            name = "asked_text"
                            value = "The whole song"
                        }
                        set {
                            name = "step"
                            value = 0
                        }
                    }
                }
                icon_button {
                    icon = "ContentCopy"
                    description = "Copy for an AI"
                    on_click {
                        set {
                            name = "out"
                            value = "writing \"${writing}\" {"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  title = ${writings[0].title == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].title, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  message = ${writings[0].message == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].message, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  point_of_view = ${writings[0].point_of_view == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "point_of_view")].answers[writings[0].point_of_view - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  who = ${writings[0].who == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "who")].answers[writings[0].who - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  when = ${writings[0].when == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "when")].answers[writings[0].when - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  place = ${writings[0].place == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "place")].answers[writings[0].place - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  want_direction = ${writings[0].want_direction == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_direction")].answers[writings[0].want_direction - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  want_effect = ${writings[0].want_effect == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_effect")].answers[writings[0].want_effect - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  audience = ${writings[0].audience == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "audience")].answers[writings[0].audience - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  insight = ${writings[0].insight == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "insight")].answers[writings[0].insight - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  response = ${writings[0].response == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "response")].answers[writings[0].response - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  tone = ${writings[0].tone == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "tone")].answers[writings[0].tone - 1]}\""}"
                        }
                        for {
                            over = range(0, size(sections))
                            as = "si"
                            set {
                                name = "out"
                                value = "${out}\n\n  section \"${si + 1}\" {\n    sort = ${si + 1}"
                            }
                            set {
                                name = "out"
                                value = "${out}\n    job = ${sections[si].job == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "job")].answers[sections[si].job - 1]}\""}"
                            }
                            set {
                                name = "out"
                                value = "${out}\n    stability = ${sections[si].stability == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "stability")].answers[sections[si].stability - 1]}\""}"
                            }
                            for {
                                over = range(0, size(lines))
                                as = "li"
                                if {
                                    when = lines[li].section == si
                                    set {
                                        name = "first_part"
                                        value = lines[li].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[li].parts
                                    }
                                    set {
                                        name = "tags"
                                        value = []
                                    }
                                    for {
                                        over = range(0, line_size)
                                        as = "k"
                                        if {
                                            when = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != 0 && index_of(tags, "\"${song_languages[find(song_languages, "id", (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language))].tag}\"") == -1
                                            set {
                                                name = "tags"
                                                value = append(tags, "\"${song_languages[find(song_languages, "id", (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language))].tag}\"")
                                            }
                                        }
                                    }
                                    set {
                                        name = "sense_names"
                                        value = []
                                    }
                                    for {
                                        over = senses
                                        as = "sense"
                                        if {
                                            when = bit_and(lines[li].senses, sense.bit) != 0
                                            set {
                                                name = "sense_names"
                                                value = append(sense_names, "\"${sense.name}\"")
                                            }
                                        }
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n\n    line \"${li + 1}\" {\n      sort = ${li + 1}\n      text = \"${replace(replace(replace(replace(lines[li].text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n      languages = [${join(tags, ", ")}]\n      senses = [${join(sense_names, ", ")}]"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      new_bit = ${lines[li].new_bit == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "new_bit")].answers[lines[li].new_bit - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      task_direction = ${lines[li].task_direction == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_direction")].answers[lines[li].task_direction - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      task_effect = ${lines[li].task_effect == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_effect")].answers[lines[li].task_effect - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      obstacle = ${lines[li].obstacle == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "obstacle")].answers[lines[li].obstacle - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      subtext = ${lines[li].subtext == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "subtext")].answers[lines[li].subtext - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      who = ${lines[li].who == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "who")].answers[lines[li].who - 1]}\""}"
                                    }
                                    for {
                                        over = range(0, size(phrases))
                                        as = "pi"
                                        if {
                                            when = phrases[pi].removed == 0 && phrases[pi].first_part >= first_part && phrases[pi].first_part < first_part + line_size
                                            set {
                                                name = "phrase_text"
                                                value = ""
                                            }
                                            for {
                                                over = range(phrases[pi].first_part, min(phrases[pi].last_part, first_part + line_size - 1) + 1)
                                                as = "k"
                                                set {
                                                    name = "phrase_text"
                                                    value = phrase_text == "" ? parts[k].text : "${phrase_text} ${parts[k].text}"
                                                }
                                            }
                                            set {
                                                name = "out"
                                                value = "${out}\n\n      phrase {\n        text = \"${replace(replace(replace(replace(phrase_text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n        language = \"${song_languages[find(song_languages, "id", phrases[pi].language)].tag}\"\n      }"
                                            }
                                        }
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n    }"
                                    }
                                }
                            }
                            set {
                                name = "out"
                                value = "${out}\n  }"
                            }
                        }
                        set {
                            name = "out"
                            value = "${out}\n}"
                        }
                        call {
                            name = "clipboard.copy"
                            text = out
                        }
                        snackbar {
                            text = "Copied. Paste it into any AI."
                        }
                    }
                }
                icon_button {
                    icon = "Contrast"
                    description = "Black and white"
                    checked = theme == "monochrome"
                    on_click {
                        set {
                            name = "theme"
                            value = theme == "monochrome" ? "neutral" : "monochrome"
                        }
                    }
                }
            }
        }
        vertical_floating_toolbar {
            when = !editing && is_width_at_least_breakpoint(width_dp_expanded_lower_bound())
            expanded = true
            align = "center_end"
            offset_x = 0 - floating_toolbar_screen_offset()
            scroll_behavior = "exit_always"
            exit_direction = "end"
            if {
                when = !editing
                icon_button {
                    icon = "Schedule"
                    description = "Time the words to a sound"
                    on_click {
                        navigate {
                            screen = "lyrics/time"
                            a = writing
                        }
                    }
                }
            }
            if {
                when = !editing
                icon_button {
                    icon = "Edit"
                    description = "Edit the words"
                    on_click {
                        set {
                            name = "typed"
                            value = ""
                        }
                        for {
                            over = range(0, size(sections))
                            as = "si"
                            set {
                                name = "section_text"
                                value = ""
                            }
                            for {
                                over = lines
                                as = "line"
                                if {
                                    when = line.section == si
                                    set {
                                        name = "section_text"
                                        value = section_text == "" ? line.text : "${section_text}\n${line.text}"
                                    }
                                }
                            }
                            set {
                                name = "typed"
                                value = typed == "" ? section_text : "${typed}\n\n${section_text}"
                            }
                        }
                        set {
                            name = "editing"
                            value = true
                        }
                    }
                }
                icon_button {
                    icon = "AutoAwesome"
                    description = "About the whole song"
                    on_click {
                        set {
                            name = "asking"
                            value = "writing"
                        }
                        set {
                            name = "asked_id"
                            value = 0
                        }
                        set {
                            name = "asked_text"
                            value = "The whole song"
                        }
                        set {
                            name = "step"
                            value = 0
                        }
                    }
                }
                icon_button {
                    icon = "ContentCopy"
                    description = "Copy for an AI"
                    on_click {
                        set {
                            name = "out"
                            value = "writing \"${writing}\" {"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  title = ${writings[0].title == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].title, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  message = ${writings[0].message == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].message, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  point_of_view = ${writings[0].point_of_view == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "point_of_view")].answers[writings[0].point_of_view - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  who = ${writings[0].who == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "who")].answers[writings[0].who - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  when = ${writings[0].when == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "when")].answers[writings[0].when - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  place = ${writings[0].place == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "place")].answers[writings[0].place - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  want_direction = ${writings[0].want_direction == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_direction")].answers[writings[0].want_direction - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  want_effect = ${writings[0].want_effect == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_effect")].answers[writings[0].want_effect - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  audience = ${writings[0].audience == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "audience")].answers[writings[0].audience - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  insight = ${writings[0].insight == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "insight")].answers[writings[0].insight - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  response = ${writings[0].response == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "response")].answers[writings[0].response - 1]}\""}"
                        }
                        set {
                            name = "out"
                            value = "${out}\n  tone = ${writings[0].tone == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "tone")].answers[writings[0].tone - 1]}\""}"
                        }
                        for {
                            over = range(0, size(sections))
                            as = "si"
                            set {
                                name = "out"
                                value = "${out}\n\n  section \"${si + 1}\" {\n    sort = ${si + 1}"
                            }
                            set {
                                name = "out"
                                value = "${out}\n    job = ${sections[si].job == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "job")].answers[sections[si].job - 1]}\""}"
                            }
                            set {
                                name = "out"
                                value = "${out}\n    stability = ${sections[si].stability == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "stability")].answers[sections[si].stability - 1]}\""}"
                            }
                            for {
                                over = range(0, size(lines))
                                as = "li"
                                if {
                                    when = lines[li].section == si
                                    set {
                                        name = "first_part"
                                        value = lines[li].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[li].parts
                                    }
                                    set {
                                        name = "tags"
                                        value = []
                                    }
                                    for {
                                        over = range(0, line_size)
                                        as = "k"
                                        if {
                                            when = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != 0 && index_of(tags, "\"${song_languages[find(song_languages, "id", (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language))].tag}\"") == -1
                                            set {
                                                name = "tags"
                                                value = append(tags, "\"${song_languages[find(song_languages, "id", (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language))].tag}\"")
                                            }
                                        }
                                    }
                                    set {
                                        name = "sense_names"
                                        value = []
                                    }
                                    for {
                                        over = senses
                                        as = "sense"
                                        if {
                                            when = bit_and(lines[li].senses, sense.bit) != 0
                                            set {
                                                name = "sense_names"
                                                value = append(sense_names, "\"${sense.name}\"")
                                            }
                                        }
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n\n    line \"${li + 1}\" {\n      sort = ${li + 1}\n      text = \"${replace(replace(replace(replace(lines[li].text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n      languages = [${join(tags, ", ")}]\n      senses = [${join(sense_names, ", ")}]"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      new_bit = ${lines[li].new_bit == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "new_bit")].answers[lines[li].new_bit - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      task_direction = ${lines[li].task_direction == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_direction")].answers[lines[li].task_direction - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      task_effect = ${lines[li].task_effect == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_effect")].answers[lines[li].task_effect - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      obstacle = ${lines[li].obstacle == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "obstacle")].answers[lines[li].obstacle - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      subtext = ${lines[li].subtext == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "subtext")].answers[lines[li].subtext - 1]}\""}"
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n      who = ${lines[li].who == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "who")].answers[lines[li].who - 1]}\""}"
                                    }
                                    for {
                                        over = range(0, size(phrases))
                                        as = "pi"
                                        if {
                                            when = phrases[pi].removed == 0 && phrases[pi].first_part >= first_part && phrases[pi].first_part < first_part + line_size
                                            set {
                                                name = "phrase_text"
                                                value = ""
                                            }
                                            for {
                                                over = range(phrases[pi].first_part, min(phrases[pi].last_part, first_part + line_size - 1) + 1)
                                                as = "k"
                                                set {
                                                    name = "phrase_text"
                                                    value = phrase_text == "" ? parts[k].text : "${phrase_text} ${parts[k].text}"
                                                }
                                            }
                                            set {
                                                name = "out"
                                                value = "${out}\n\n      phrase {\n        text = \"${replace(replace(replace(replace(phrase_text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n        language = \"${song_languages[find(song_languages, "id", phrases[pi].language)].tag}\"\n      }"
                                            }
                                        }
                                    }
                                    set {
                                        name = "out"
                                        value = "${out}\n    }"
                                    }
                                }
                            }
                            set {
                                name = "out"
                                value = "${out}\n  }"
                            }
                        }
                        set {
                            name = "out"
                            value = "${out}\n}"
                        }
                        call {
                            name = "clipboard.copy"
                            text = out
                        }
                        snackbar {
                            text = "Copied. Paste it into any AI."
                        }
                    }
                }
                icon_button {
                    icon = "Contrast"
                    description = "Black and white"
                    checked = theme == "monochrome"
                    on_click {
                        set {
                            name = "theme"
                            value = theme == "monochrome" ? "neutral" : "monochrome"
                        }
                    }
                }
            }
        }
        snackbar_host {
            padding_bottom = !editing && !is_width_at_least_breakpoint(width_dp_expanded_lower_bound()) ? floating_toolbar_container_size() + floating_toolbar_screen_offset() : 0
        }

        # Writing: the page is the text, nothing else.
        if {
            when = editing
            column {
                fill_max_size = true
                scroll = "vertical"
                padding_horizontal = 12
                text_field {
                    value = typed
                    filled = true
                    bare = true
                    placeholder = "Start writing. Leave a blank line between parts."
                    font = "${api_url()}/lyrics/newsreader.ttf"
                    fallback_fonts = fallbacks
                    font_size = 22
                    line_height = 36
                    fill_max_width = true
                    on_change {
                        set {
                            name = "typed"
                            value = it
                        }
                    }
                }
                # Typing starts the autosave: every key restarts its second.
                effect {
                    keys = [typed]
                    if {
                        when = typed != saved_text
                        set {
                            name = "typed_at"
                            value = now()
                        }
                        launch {
                            name = "autosave"
                            steps = "autosave"
                        }
                    }
                }
            }
        }

        # Reading: the lyrics, set large, each part marked only by space and a quiet label.
        if {
            when = !editing && loaded
            column {
                fill_max_size = true
                scroll = "vertical"
                # Material's 16 dp page margin; each tappable line and part carries its own 16 dp inside, as a list
                # item does, so the words sit at 32 dp and the hover and press tint fills the item.
                padding_horizontal = 16
                padding_top = 8
                padding_bottom = 96
                # Clear of the toolbar when it stands at the end edge.
                padding_end = is_width_at_least_breakpoint(width_dp_expanded_lower_bound()) ? floating_toolbar_container_size() + floating_toolbar_screen_offset() * 2 : 0
                            if {
                                when = !tip_seen && size(lines) > 0
                                surface {
                                    fill_max_width = true
                                    shape = "large"
                                    color = "surface_container_high"
                                    margin_top = 12
                                    # Material's 16 dp card padding, so the tip's words line up with the lines below.
                                    row {
                                        fill_max_width = true
                                        item_align = "center"
                                        padding_start = 16
                                        padding_end = 4
                                        padding_vertical = 12
                                        column {
                                            weight = 1
                                            spaced_by = 2
                                            text {
                                                value = "More than one language?"
                                                style = "title_small"
                                            }
                                            text {
                                                value = "Hold any word to set its language."
                                                style = "body_medium"
                                                color = "on_surface_variant"
                                            }
                                        }
                                        icon_button {
                                            icon = "Close"
                                            description = "Close tip"
                                            on_click {
                                                set {
                                                    name = "tip_seen"
                                                    value = true
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                for {
                    over = range(0, size(sections))
                    as = "si"
                    # Tappable, so it is a list item: the words padded inside a rounded shape that the hover and press
                    # tint fills, Material's state layer on a shaped container.
                    text {
                        value = sections[si].job == 0 ? "Part ${si + 1}" : jobs[sections[si].job - 1]
                        style = "label_medium"
                        color = "on_surface_variant"
                        margin_top = 20
                        padding_horizontal = 16
                        padding_vertical = 8
                        shape = "medium"
                        on_click {
                            set {
                                name = "asking"
                                value = "section"
                            }
                            set {
                                name = "asked_id"
                                value = si
                            }
                            set {
                                name = "asked_text"
                                value = "This part"
                            }
                            set {
                                name = "step"
                                value = 0
                            }
                        }
                    }
                    for {
                        over = range(0, size(lines))
                        as = "li"
                        if {
                            when = lines[li].section == si
                            # Each line is Material's list item, grouped by its part: the item gives the padding, the
                            # rounded shape and the hover and press tint.
                            segmented_list_item {
                                index = li - find(lines, "section", si)
                                count = count_where(lines, "section", si)
                                on_click {
                                    # A line's questions open on a page of their own, as a held word's language does.
                                    navigate {
                                        screen = "lyrics/line"
                                        a = li
                                        b = "writing=${writing}"
                                    }
                                }
                                headline {
                                # Tap the line for its questions; hold a word for its language. A word in another language than most of the
                                # line is underlined.
                                box {
                                    text {
                                        value = lines[li].text
                                        shared_bounds = li == 0 ? "line_${writing}" : ""
                                        resize_mode = "scale_to_bounds"
                                        font = "${api_url()}/lyrics/newsreader.ttf"
                                        fallback_fonts = fallbacks
                                        font_size = 24
                                        line_height = 38
                                        padding_vertical = 4
                                        underline_words = lines[li].underline == "" ? [] : split(lines[li].underline, " ")
                                        highlight_words = held_line == li + 1 || sliding_line == li + 1 ? range(held_word, held_last + 1) : []
                                        on_select_words {
                                            set {
                                                name = "held_word"
                                                value = it.word
                                            }
                                            set {
                                                name = "held_last"
                                                value = it.last
                                            }
                                            set {
                                                name = "sliding_line"
                                                value = li + 1
                                            }
                                        }
                                        on_long_press_word {
                                            set {
                                                name = "sliding_line"
                                                value = 0
                                            }
                                            set {
                                                name = "held_last"
                                                value = it.last
                                            }
                                            set {
                                                name = "tip_seen"
                                                value = true
                                            }
                                            set {
                                                name = "held_word"
                                                value = it.word
                                            }
                                            set {
                                                name = "held_x"
                                                value = it.x
                                            }
                                            set {
                                                name = "held_y"
                                                value = it.bottom - it.height
                                            }
                                            set {
                                                name = "held_line"
                                                value = li + 1
                                            }
                                        }
                                    }
                                    menu {
                                        expanded = held_line == li + 1
                                        anchor_x = held_x
                                        anchor_y = held_y
                                        on_dismiss {
                                            set {
                                                name = "held_line"
                                                value = 0
                                            }
                                        }
                                        # The song's own languages, the held words' own ticked; any other is a search away.
                                        for {
                                            over = song_languages
                                            as = "language"
                                            if {
                                                when = (parts[lines[li].first_part + held_word].language != 0 ? parts[lines[li].first_part + held_word].language : writings[0].language) == language.id && (parts[lines[li].first_part + held_last].language != 0 ? parts[lines[li].first_part + held_last].language : writings[0].language) == language.id
                                                item {
                                                    label = language.english
                                                    trailing_icon = "Check"
                                                    on_click {
                                                        set {
                                                            name = "held_line"
                                                            value = 0
                                                        }
                                                    }
                                                }
                                            }
                                            if {
                                                when = !((parts[lines[li].first_part + held_word].language != 0 ? parts[lines[li].first_part + held_word].language : writings[0].language) == language.id && (parts[lines[li].first_part + held_last].language != 0 ? parts[lines[li].first_part + held_last].language : writings[0].language) == language.id)
                                                item {
                                                    label = language.english
                                                    on_click {
                                                        set {
                                                            name = "first_part"
                                                            value = lines[li].first_part
                                                        }
                                                        set {
                                                            name = "line_size"
                                                            value = lines[li].parts
                                                        }
                                                        for {
                                                            over = range(held_word, held_last + 1)
                                                            as = "k"
                                                            call {
                                                                name = "table.read"
                                                                table = "api.lyrics.words"
                                                                into = "held_bytes"
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "api.lyrics.words"
                                                                body = record("word", { text = parts[first_part + k].text, language = language.id })
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "api.lyrics.queue"
                                                                body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/words", table = "api.lyrics.words", row = bytes_len(held_bytes) / 192, row_size = 192 })
                                                            }
                                                            launch {
                                                                name = "send"
                                                                steps = "send"
                                                            }
                                                            call {
                                                                name = "table.update"
                                                                table = "api.lyrics.writings.${writing}.parts"
                                                                as = "part"
                                                                into = "held_rows"
                                                                update = rows_put(held_rows, first_part + k, "language", language.id)
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "api.lyrics.queue"
                                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${first_part + k}/language?value=${url_encode(language.id)}", writing = writing })
                                                            }
                                                            launch {
                                                                name = "send"
                                                                steps = "send"
                                                            }
                                                        }
                                                        for {
                                                            over = range(0, size(phrases))
                                                            as = "pi"
                                                            if {
                                                                when = phrases[pi].removed == 0 && phrases[pi].first_part >= first_part && phrases[pi].first_part < first_part + line_size && phrases[pi].first_part - first_part <= held_last && phrases[pi].last_part - first_part >= held_word
                                                                call {
                                                                    name = "table.update"
                                                                    table = "api.lyrics.writings.${writing}.phrases"
                                                                    as = "phrase"
                                                                    into = "held_rows"
                                                                    update = rows_put(held_rows, pi, "removed", 1)
                                                                }
                                                                call {
                                                                    name = "table.append"
                                                                    table = "api.lyrics.queue"
                                                                    body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/phrases/${pi}/removed?value=${url_encode(1)}", writing = writing })
                                                                }
                                                                launch {
                                                                    name = "send"
                                                                    steps = "send"
                                                                }
                                                            }
                                                        }
                                                        if {
                                                            when = held_last > held_word
                                                            call {
                                                                name = "table.read"
                                                                table = "api.lyrics.writings.${writing}.phrases"
                                                                into = "held_bytes"
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "api.lyrics.writings.${writing}.phrases"
                                                                body = record("phrase", { first_part = first_part + held_word, last_part = first_part + held_last, language = language.id })
                                                            }
                                                            call {
                                                                name = "table.append"
                                                                table = "api.lyrics.queue"
                                                                body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings/{id}/phrases", table = "api.lyrics.writings.${writing}.phrases", row = bytes_len(held_bytes) / 16, row_size = 16, writing = writing })
                                                            }
                                                            launch {
                                                                name = "send"
                                                                steps = "send"
                                                            }
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings.${writing}.parts"
                                                            as = "part"
                                                            into = "parts"
                                                        }
                                                        set {
                                                            name = "first_part"
                                                            value = lines[li].first_part
                                                        }
                                                        set {
                                                            name = "line_size"
                                                            value = lines[li].parts
                                                        }
                                                        set {
                                                            name = "line_text"
                                                            value = ""
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            set {
                                                                name = "line_text"
                                                                value = line_text == "" ? parts[first_part + k].text : "${line_text} ${parts[first_part + k].text}"
                                                            }
                                                        }
                                                        set {
                                                            name = "main_language"
                                                            value = 0
                                                        }
                                                        set {
                                                            name = "most"
                                                            value = 0
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            set {
                                                                name = "times"
                                                                value = 0
                                                            }
                                                            for {
                                                                over = range(0, line_size)
                                                                as = "j"
                                                                if {
                                                                    when = (parts[first_part + j].language != 0 ? parts[first_part + j].language : writings[0].language) == (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language)
                                                                    set {
                                                                        name = "times"
                                                                        value = times + 1
                                                                    }
                                                                }
                                                            }
                                                            if {
                                                                when = times > most
                                                                set {
                                                                    name = "most"
                                                                    value = times
                                                                }
                                                                set {
                                                                    name = "main_language"
                                                                    value = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language)
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "underline_text"
                                                            value = ""
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            if {
                                                                when = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != 0 && (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != main_language
                                                                set {
                                                                    name = "underline_text"
                                                                    value = underline_text == "" ? str(k) : "${underline_text} ${k}"
                                                                }
                                                            }
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "text", line_text)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/text?value=${url_encode(line_text)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "language", main_language)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/language?value=${url_encode(main_language)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "underline", underline_text)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/underline?value=${url_encode(underline_text)}", writing = writing })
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
                                                            name = "song_languages"
                                                            value = []
                                                        }
                                                        for {
                                                            over = parts
                                                            as = "part"
                                                            if {
                                                                when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(song_languages, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
                                                                call {
                                                                    name = "table.read"
                                                                    table = "api.lyrics.languages"
                                                                    as = "language"
                                                                    into = "all_languages"
                                                                }
                                                                set {
                                                                    name = "one"
                                                                    value = find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language)) >= 0 ? [all_languages[find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language))]] : []
                                                                }
                                                                set {
                                                                    name = "song_languages"
                                                                    value = append(song_languages, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "song_languages"
                                                            value = reverse(sort_by(song_languages, "count"))
                                                        }
                                                        set {
                                                            name = "loaded"
                                                            value = false
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings"
                                                            as = "writing"
                                                            row = writing
                                                            into = "writings"
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings.${writing}.sections"
                                                            as = "section"
                                                            into = "sections"
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "lines"
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings.${writing}.parts"
                                                            as = "part"
                                                            into = "parts"
                                                        }
                                                        call {
                                                            name = "table.read"
                                                            table = "api.lyrics.writings.${writing}.phrases"
                                                            as = "phrase"
                                                            into = "phrases"
                                                        }
                                                        set {
                                                            name = "song_languages"
                                                            value = []
                                                        }
                                                        for {
                                                            over = parts
                                                            as = "part"
                                                            if {
                                                                when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(song_languages, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
                                                                call {
                                                                    name = "table.read"
                                                                    table = "api.lyrics.languages"
                                                                    as = "language"
                                                                    into = "all_languages"
                                                                }
                                                                set {
                                                                    name = "one"
                                                                    value = find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language)) >= 0 ? [all_languages[find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language))]] : []
                                                                }
                                                                set {
                                                                    name = "song_languages"
                                                                    value = append(song_languages, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "song_languages"
                                                            value = reverse(sort_by(song_languages, "count"))
                                                        }
                                                        set {
                                                            name = "loaded"
                                                            value = true
                                                        }
                                                        set {
                                                            name = "held_line"
                                                            value = 0
                                                        }
                                                        # Logged as EVENT_WORD_LANGUAGE_SET (106). 
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.logs"
                                                            body = record("log", { sent = now(), event = 106, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0, slot = li + 1 })
                                                        }
                                                        launch {
                                                            name = "send_logs"
                                                            steps = "send_logs"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = size(song_languages) > 0
                                            divider {}
                                        }
                                        # The same languages for every word, now and later: the writing's language, which unmarked words read as.
                                        for {
                                            over = song_languages
                                            as = "language"
                                            item {
                                                label = "${language.english} for the whole writing"
                                                on_click {
                                                    call {
                                                        name = "table.write"
                                                        table = "api.lyrics.writings"
                                                        as = "writing"
                                                        row = writing
                                                        set = { language = language.id }
                                                    }
                                                    call {
                                                        name = "table.append"
                                                        table = "api.lyrics.queue"
                                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/language?value=${url_encode(language.id)}", writing = writing })
                                                    }
                                                    launch {
                                                        name = "send"
                                                        steps = "send"
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings"
                                                        as = "writing"
                                                        row = writing
                                                        into = "writings"
                                                    }
                                                    for {
                                                        over = range(0, size(lines))
                                                        as = "li"
                                                        set {
                                                            name = "first_part"
                                                            value = lines[li].first_part
                                                        }
                                                        set {
                                                            name = "line_size"
                                                            value = lines[li].parts
                                                        }
                                                        set {
                                                            name = "line_text"
                                                            value = ""
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            set {
                                                                name = "line_text"
                                                                value = line_text == "" ? parts[first_part + k].text : "${line_text} ${parts[first_part + k].text}"
                                                            }
                                                        }
                                                        set {
                                                            name = "main_language"
                                                            value = 0
                                                        }
                                                        set {
                                                            name = "most"
                                                            value = 0
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            set {
                                                                name = "times"
                                                                value = 0
                                                            }
                                                            for {
                                                                over = range(0, line_size)
                                                                as = "j"
                                                                if {
                                                                    when = (parts[first_part + j].language != 0 ? parts[first_part + j].language : writings[0].language) == (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language)
                                                                    set {
                                                                        name = "times"
                                                                        value = times + 1
                                                                    }
                                                                }
                                                            }
                                                            if {
                                                                when = times > most
                                                                set {
                                                                    name = "most"
                                                                    value = times
                                                                }
                                                                set {
                                                                    name = "main_language"
                                                                    value = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language)
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "underline_text"
                                                            value = ""
                                                        }
                                                        for {
                                                            over = range(0, line_size)
                                                            as = "k"
                                                            if {
                                                                when = (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != 0 && (parts[first_part + k].language != 0 ? parts[first_part + k].language : writings[0].language) != main_language
                                                                set {
                                                                    name = "underline_text"
                                                                    value = underline_text == "" ? str(k) : "${underline_text} ${k}"
                                                                }
                                                            }
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "text", line_text)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/text?value=${url_encode(line_text)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "language", main_language)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/language?value=${url_encode(main_language)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.lines"
                                                            as = "line"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, li, "underline", underline_text)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${li}/underline?value=${url_encode(underline_text)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                    }
                                                    set {
                                                        name = "loaded"
                                                        value = false
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings"
                                                        as = "writing"
                                                        row = writing
                                                        into = "writings"
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings.${writing}.sections"
                                                        as = "section"
                                                        into = "sections"
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings.${writing}.lines"
                                                        as = "line"
                                                        into = "lines"
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings.${writing}.parts"
                                                        as = "part"
                                                        into = "parts"
                                                    }
                                                    call {
                                                        name = "table.read"
                                                        table = "api.lyrics.writings.${writing}.phrases"
                                                        as = "phrase"
                                                        into = "phrases"
                                                    }
                                                    set {
                                                        name = "song_languages"
                                                        value = []
                                                    }
                                                    for {
                                                        over = parts
                                                        as = "part"
                                                        if {
                                                            when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(song_languages, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
                                                            call {
                                                                name = "table.read"
                                                                table = "api.lyrics.languages"
                                                                as = "language"
                                                                into = "all_languages"
                                                            }
                                                            set {
                                                                name = "one"
                                                                value = find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language)) >= 0 ? [all_languages[find(all_languages, "id", (part.language != 0 ? part.language : writings[0].language))]] : []
                                                            }
                                                            set {
                                                                name = "song_languages"
                                                                value = append(song_languages, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                                                            }
                                                        }
                                                    }
                                                    set {
                                                        name = "song_languages"
                                                        value = reverse(sort_by(song_languages, "count"))
                                                    }
                                                    set {
                                                        name = "loaded"
                                                        value = true
                                                    }
                                                    set {
                                                        name = "held_line"
                                                        value = 0
                                                    }
                                                    # Logged as EVENT_WRITING_LANGUAGE_SET (107). 
                                                    call {
                                                        name = "table.append"
                                                        table = "api.lyrics.logs"
                                                        body = record("log", { sent = now(), event = 107, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0 })
                                                    }
                                                    launch {
                                                        name = "send_logs"
                                                        steps = "send_logs"
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = size(song_languages) > 0
                                            divider {}
                                        }
                                        item {
                                            label = "Other language…"
                                            trailing_icon = "KeyboardArrowRight"
                                            on_click {
                                                set {
                                                    name = "held_line"
                                                    value = 0
                                                }
                                                navigate {
                                                    screen = "lyrics/language"
                                                    a = li
                                                    b = "writing=${writing}&word=${held_word}&last=${held_last}"
                                                }
                                            }
                                        }
                                    }
                                }
                                if {
                                    when = lines[li].new_bit != 0 || lines[li].task_direction != 0 || lines[li].obstacle != 0 || lines[li].subtext != 0
                                    box {
                                        size = 6
                                        shape = "circle"
                                        background = "primary"
                                        margin_start = 8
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

    # One question at a time about what was tapped.
    bottom_sheet {
        visible = asking != ""
        on_dismiss {
            set {
                name = "asking"
                value = ""
            }
        }
        column {
            padding_horizontal = 24
            padding_bottom = 32
            spaced_by = 12
            text {
                value = asked_text
                style = "body_medium"
                color = "on_surface_variant"
            }
            for {
                over = asking == "line" ? [line_questions[min(step, size(line_questions) - 1)]] : asking == "section" ? [section_questions[min(step, size(section_questions) - 1)]] : asking == "writing" ? [writing_questions[min(step, size(writing_questions) - 1)]] : []
                as = "question"
                column {
                    spaced_by = 8
                    text {
                        value = question.question
                        style = "headline_small"
                    }
                    # The row the question is about: the writing itself, or the section or line in the slot tapped.
                    for {
                        over = asking == "line" ? [lines[asked_id]] : asking == "section" ? [sections[asked_id]] : asking == "writing" ? [writings[0]] : []
                        as = "row"
                        column {
                            spaced_by = 4
                            for {
                                over = range(0, size(question.answers))
                                as = "i"
                                surface {
                                    fill_max_width = true
                                    shape = "large"
                                    tone = get(row, question.field) == i + 1 ? "secondary_container" : "surface_container"
                                    on_click {
                                        # Logged as EVENT_ANSWER_PICKED (105), with the question and the answer. 
                                        call {
                                            name = "table.append"
                                            table = "api.lyrics.logs"
                                            body = record("log", { sent = now(), event = 105, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0, slot = asking == "writing" ? 0 : asked_id + 1, question = question.route, answer = i + 1 })
                                        }
                                        launch {
                                            name = "send_logs"
                                            steps = "send_logs"
                                        }
                                        if {
                                            when = asking == "line"
                                            call {
                                                name = "table.update"
                                                table = "api.lyrics.writings.${writing}.lines"
                                                as = "line"
                                                into = "held_rows"
                                                update = rows_put(held_rows, asked_id, question.field, i + 1)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${asked_id}/${question.field}?value=${url_encode(i + 1)}", writing = writing })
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
                                                row = writing
                                                set = { senses = senses_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/senses?value=${url_encode(senses_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.write"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                set = { jobs = jobs_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/jobs?value=${url_encode(jobs_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.write"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                set = { stability = stability_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/stability?value=${url_encode(stability_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                        }
                                        if {
                                            when = asking == "section"
                                            call {
                                                name = "table.update"
                                                table = "api.lyrics.writings.${writing}.sections"
                                                as = "section"
                                                into = "held_rows"
                                                update = rows_put(held_rows, asked_id, question.field, i + 1)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/sections/${asked_id}/${question.field}?value=${url_encode(i + 1)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.read"
                                                table = "api.lyrics.writings.${writing}.sections"
                                                as = "section"
                                                into = "sections"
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
                                                row = writing
                                                set = { senses = senses_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/senses?value=${url_encode(senses_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.write"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                set = { jobs = jobs_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/jobs?value=${url_encode(jobs_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.write"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                set = { stability = stability_all }
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/stability?value=${url_encode(stability_all)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                        }
                                        if {
                                            when = asking == "writing"
                                            call {
                                                name = "table.write"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                set = put({}, question.field, i + 1)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/${question.field}?value=${url_encode(i + 1)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            call {
                                                name = "table.read"
                                                table = "api.lyrics.writings"
                                                as = "writing"
                                                row = writing
                                                into = "writings"
                                            }
                                        }
                                        set {
                                            name = "step"
                                            value = step + 1
                                        }
                                        if {
                                            when = (asking == "line" && step >= size(line_questions)) || (asking == "section" && step >= size(section_questions)) || (asking == "writing" && step >= size(writing_questions))
                                            set {
                                                name = "asking"
                                                value = ""
                                            }
                                        }
                                    }
                                    text {
                                        value = question.answers[i]
                                        style = "title_medium"
                                        padding_horizontal = 20
                                        padding_vertical = 16
                                    }
                                }
                            }
                        }
                    }
                    row {
                        fill_max_width = true
                        spaced_by = 8
                        text_button {
                            label = "Skip"
                            on_click {
                                # Logged as EVENT_QUESTION_SKIPPED (112), with the question. 
                                call {
                                    name = "table.append"
                                    table = "api.lyrics.logs"
                                    body = record("log", { sent = now(), event = 112, screen = 2, writing = size(writings) > 0 ? writings[0].id : 0, slot = asking == "writing" ? 0 : asked_id + 1, question = question.route })
                                }
                                launch {
                                    name = "send_logs"
                                    steps = "send_logs"
                                }
                                set {
                                    name = "step"
                                    value = step + 1
                                }
                                if {
                                    when = (asking == "line" && step >= size(line_questions)) || (asking == "section" && step >= size(section_questions)) || (asking == "writing" && step >= size(writing_questions))
                                    set {
                                        name = "asking"
                                        value = ""
                                    }
                                }
                            }
                        }
                        text_button {
                            label = "Done"
                            on_click {
                                set {
                                    name = "asking"
                                    value = ""
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
