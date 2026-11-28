screen "lyrics/language" {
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
    seed = "#7E57C2"
    # The colour the screens sit on while they move: this page's background.
    backdrop = "background"
    # The line the word is in; the writing and the word's place in the line come in the address.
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
    state "word" {
        value = ""
    }
    state "last" {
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
    # The writing's lines, words and phrases, its languages first used first, every language, the languages matching
    # the search; how many of its words are in each of its languages; the words held.
    state "writings" {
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
    state "listed" {
        value = []
    }
    state "one" {
        value = []
    }
    state "all" {
        value = []
    }
    state "batch" {
        value = []
    }
    state "made_word" {
        value = []
    }
    state "made_phrase" {
        value = []
    }
    state "song_languages" {
        value = []
    }
    state "first_part" {
        value = 0
    }
    state "line_size" {
        value = 0
    }
    state "held_word" {
        value = 0
    }
    state "held_last" {
        value = 0
    }
    state "main_language" {
        value = 0
    }
    state "most" {
        value = 0
    }
    state "times" {
        value = 0
    }
    state "query" {
        value = ""
    }
    state "held_text" {
        value = ""
    }
    state "picked" {
        value = ""
    }
    state "line_text" {
        value = ""
    }
    state "underline_text" {
        value = ""
    }
    state "counts" {
        value = {}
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
            name = "batch"
            value = []
        }
        call {
            name = "table.read"
            table = "api.lyrics.languages"
            as = "language"
            into = "all"
        }
        set {
            name = "listed"
            value = []
        }
        for {
            over = parts
            as = "part"
            if {
                when = (part.language != 0 ? part.language : writings[0].language) != 0 && find(listed, "id", (part.language != 0 ? part.language : writings[0].language)) == -1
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
                    name = "listed"
                    value = append(listed, { id = one[0].id, tag = one[0].tag, english = one[0].english, own = one[0].own, count = count_where(parts, "language", one[0].id) + (one[0].id == writings[0].language ? count_where(parts, "language", 0) : 0) })
                }
            }
        }
        set {
            name = "listed"
            value = reverse(sort_by(listed, "count"))
        }
        set {
            name = "held_word"
            value = number(word)
        }
        set {
            name = "held_last"
            value = number(last)
        }
        set {
            name = "counts"
            value = {}
        }
        for {
            over = parts
            as = "part"
            set {
                name = "counts"
                value = put(counts, str((part.language != 0 ? part.language : writings[0].language)), (has(counts, str((part.language != 0 ? part.language : writings[0].language))) ? get(counts, str((part.language != 0 ? part.language : writings[0].language))) : 0) + 1)
            }
        }
        set {
            name = "first_part"
            value = lines[number(line)].first_part
        }
        set {
            name = "held_text"
            value = ""
        }
        for {
            over = range(held_word, held_last + 1)
            as = "k"
            set {
                name = "held_text"
                value = held_text == "" ? parts[first_part + k].text : "${held_text} ${parts[first_part + k].text}"
            }
        }
        set {
            name = "loaded"
            value = true
        }
        # Logged as EVENT_SCREEN_OPENED (100). 
        call {
            name = "table.append"
            table = "api.lyrics.logs"
            body = record("log", { sent = now(), event = 100, screen = 3, writing = size(writings) > 0 ? writings[0].id : 0, slot = number(line) + 1 })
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
                                    body = record("log", { sent = now(), event = 109, level = 13, status = 412, screen = 3, writing = queued_writing[0].id })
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

    scaffold {
        fill_max_size = true
        wrap_content_width = "center"
        width_in_max = "expanded"
        fill_max_width = true
        top_app_bar {
            title = ""
            back = true
        }

        column {
            fill_max_size = true

            column {
                fill_max_width = true
                padding_horizontal = 28
                padding_bottom = 12
                text {
                    value = "“${held_text}”"
                    font = "${api_url()}/lyrics/newsreader.ttf"
                    fallback_fonts = fallbacks
                    font_size = 36
                    line_height = 44
                }
                text {
                    value = word == last ? "What language is this word in?" : "What language are these words in?"
                    font = "${api_url()}/lyrics/newsreader.ttf"
                    fallback_fonts = fallbacks
                    font_size = 18
                    line_height = 26
                    color = "on_surface_variant"
                    padding_top = 4
                    padding_bottom = 20
                }
                text_field {
                    value = query
                    filled = true
                    no_indicator = true
                    shape = "extra_large"
                    single_line = true
                    icon = "Search"
                    placeholder = "Search languages"
                    fill_max_width = true
                    trailing {
                        if {
                            when = query != ""
                            icon_button {
                                icon = "Close"
                                description = "Clear search"
                                on_click {
                                    set {
                                        name = "query"
                                        value = ""
                                    }
                                }
                            }
                        }
                    }
                    on_change {
                        set {
                            name = "query"
                            value = it
                        }
                        if {
                            when = trim(it) != ""

                        }
                    }
                }
            }

            # Without a search: the song's own languages first, then every language. With one: just the matches.
            lazy_column {
                fill_max_width = true
                weight = 1
                padding_bottom = 32
                if {
                    when = trim(query) == ""
                    sticky_header {
                        key = "in_song"
                        box {
                            fill_max_width = true
                            background = "surface"
                            padding_horizontal = 28
                            padding_top = 20
                            padding_bottom = 8
                            text {
                                value = "In this song"
                                style = "label_large"
                                color = "on_surface_variant"
                            }
                        }
                    }
                    for {
                        over = loaded ? listed : []
                        as = "row"
                        row {
                            key = "song_${row.id}"
                            fill_max_width = true
                            item_align = "center"
                            padding_horizontal = 28
                            padding_vertical = 12
                            on_click {
                                for {
                                    over = [row]
                                    as = "language"
                                    set {
                                        name = "first_part"
                                        value = lines[number(line)].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[number(line)].parts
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
                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${first_part + k}/language?value=${url_encode(language.id)}", writing = number(writing) })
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
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/phrases/${pi}/removed?value=${url_encode(1)}", writing = number(writing) })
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
                                            body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings/{id}/phrases", table = "api.lyrics.writings.${writing}.phrases", row = bytes_len(held_bytes) / 16, row_size = 16, writing = number(writing) })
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
                                        value = lines[number(line)].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[number(line)].parts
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
                                        update = rows_put(held_rows, number(line), "text", line_text)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/text?value=${url_encode(line_text)}", writing = number(writing) })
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
                                        update = rows_put(held_rows, number(line), "language", main_language)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/language?value=${url_encode(main_language)}", writing = number(writing) })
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
                                        update = rows_put(held_rows, number(line), "underline", underline_text)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/underline?value=${url_encode(underline_text)}", writing = number(writing) })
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
                                }
                                # Logged as EVENT_LANGUAGE_PICKED (111). 
                                call {
                                    name = "table.append"
                                    table = "api.lyrics.logs"
                                    body = record("log", { sent = now(), event = 111, screen = 3, writing = size(writings) > 0 ? writings[0].id : 0, slot = number(line) + 1 })
                                }
                                launch {
                                    name = "send_logs"
                                    steps = "send_logs"
                                }
                                back {}
                            }
                            column {
                                weight = 1
                                text {
                                    value = row.english
                                    font = "${api_url()}/lyrics/newsreader.ttf"
                                    fallback_fonts = fallbacks
                                    font_size = 21
                                    line_height = 28
                                }
                                text {
                                    value = "${row.own == row.english || row.own == "" ? "" : "${row.own} · "}${has(counts, str(row.id)) ? get(counts, str(row.id)) : 0} ${has(counts, str(row.id)) && get(counts, str(row.id)) == 1 ? "word" : "words"}"
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                }
                            }
                            if {
                                when = row.id == (parts[lines[number(line)].first_part + held_word].language != 0 ? parts[lines[number(line)].first_part + held_word].language : writings[0].language)
                                icon {
                                    name = "Check"
                                    tint = "primary"
                                }
                            }
                        }
                    }
                    sticky_header {
                        key = "all"
                        box {
                            fill_max_width = true
                            background = "surface"
                            padding_horizontal = 28
                            padding_top = 28
                            padding_bottom = 8
                            text {
                                value = "All languages"
                                style = "label_large"
                                color = "on_surface_variant"
                            }
                        }
                    }
                    for {
                        over = loaded ? all : []
                        as = "row"
                        row {
                            key = "all_${row.id}"
                            fill_max_width = true
                            item_align = "center"
                            padding_horizontal = 28
                            padding_vertical = 12
                            on_click {
                                for {
                                    over = [row]
                                    as = "language"
                                    set {
                                        name = "first_part"
                                        value = lines[number(line)].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[number(line)].parts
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
                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${first_part + k}/language?value=${url_encode(language.id)}", writing = number(writing) })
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
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/phrases/${pi}/removed?value=${url_encode(1)}", writing = number(writing) })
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
                                            body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings/{id}/phrases", table = "api.lyrics.writings.${writing}.phrases", row = bytes_len(held_bytes) / 16, row_size = 16, writing = number(writing) })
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
                                        value = lines[number(line)].first_part
                                    }
                                    set {
                                        name = "line_size"
                                        value = lines[number(line)].parts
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
                                        update = rows_put(held_rows, number(line), "text", line_text)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/text?value=${url_encode(line_text)}", writing = number(writing) })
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
                                        update = rows_put(held_rows, number(line), "language", main_language)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/language?value=${url_encode(main_language)}", writing = number(writing) })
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
                                        update = rows_put(held_rows, number(line), "underline", underline_text)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/underline?value=${url_encode(underline_text)}", writing = number(writing) })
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
                                }
                                # Logged as EVENT_LANGUAGE_PICKED (111). 
                                call {
                                    name = "table.append"
                                    table = "api.lyrics.logs"
                                    body = record("log", { sent = now(), event = 111, screen = 3, writing = size(writings) > 0 ? writings[0].id : 0, slot = number(line) + 1 })
                                }
                                launch {
                                    name = "send_logs"
                                    steps = "send_logs"
                                }
                                back {}
                            }
                            column {
                                weight = 1
                                text {
                                    value = row.english
                                    font = "${api_url()}/lyrics/newsreader.ttf"
                                    fallback_fonts = fallbacks
                                    font_size = 21
                                    line_height = 28
                                }
                                if {
                                    when = row.own != "" && row.own != row.english
                                    text {
                                        value = row.own
                                        style = "body_medium"
                                        color = "on_surface_variant"
                                    }
                                }
                            }

                        }
                    }
                    else {
                        for {
                            over = loaded ? all : []
                            as = "row"
                            if {
                                when = starts_with(lower(row.english), lower(trim(query))) || contains(lower(row.english), " ${lower(trim(query))}") || contains(lower(row.english), "(${lower(trim(query))}") || starts_with(lower(row.own), lower(trim(query))) || contains(lower(row.own), " ${lower(trim(query))}") || lower(row.tag) == lower(trim(query))
                            row {
                                key = "found_${row.id}"
                                fill_max_width = true
                                item_align = "center"
                                padding_horizontal = 28
                                padding_vertical = 12
                                on_click {
                                    for {
                                        over = [row]
                                        as = "language"
                                        set {
                                            name = "first_part"
                                            value = lines[number(line)].first_part
                                        }
                                        set {
                                            name = "line_size"
                                            value = lines[number(line)].parts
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
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${first_part + k}/language?value=${url_encode(language.id)}", writing = number(writing) })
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
                                                    body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/phrases/${pi}/removed?value=${url_encode(1)}", writing = number(writing) })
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
                                                body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings/{id}/phrases", table = "api.lyrics.writings.${writing}.phrases", row = bytes_len(held_bytes) / 16, row_size = 16, writing = number(writing) })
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
                                            value = lines[number(line)].first_part
                                        }
                                        set {
                                            name = "line_size"
                                            value = lines[number(line)].parts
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
                                            update = rows_put(held_rows, number(line), "text", line_text)
                                        }
                                        call {
                                            name = "table.append"
                                            table = "api.lyrics.queue"
                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/text?value=${url_encode(line_text)}", writing = number(writing) })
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
                                            update = rows_put(held_rows, number(line), "language", main_language)
                                        }
                                        call {
                                            name = "table.append"
                                            table = "api.lyrics.queue"
                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/language?value=${url_encode(main_language)}", writing = number(writing) })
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
                                            update = rows_put(held_rows, number(line), "underline", underline_text)
                                        }
                                        call {
                                            name = "table.append"
                                            table = "api.lyrics.queue"
                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/lines/${number(line)}/underline?value=${url_encode(underline_text)}", writing = number(writing) })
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
                                    }
                                    # Logged as EVENT_LANGUAGE_PICKED (111). 
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.logs"
                                        body = record("log", { sent = now(), event = 111, screen = 3, writing = size(writings) > 0 ? writings[0].id : 0, slot = number(line) + 1 })
                                    }
                                    launch {
                                        name = "send_logs"
                                        steps = "send_logs"
                                    }
                                    back {}
                                }
                                column {
                                    weight = 1
                                    text {
                                        value = row.english
                                        font = "${api_url()}/lyrics/newsreader.ttf"
                                        fallback_fonts = fallbacks
                                        font_size = 21
                                        line_height = 28
                                    }
                                    if {
                                        when = row.own != "" && row.own != row.english
                                        text {
                                            value = row.own
                                            style = "body_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                                if {
                                    when = row.id == (parts[lines[number(line)].first_part + held_word].language != 0 ? parts[lines[number(line)].first_part + held_word].language : writings[0].language)
                                    icon {
                                        name = "Check"
                                        tint = "primary"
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
