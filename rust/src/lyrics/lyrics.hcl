screen "lyrics" {
    # Opened from the launcher's tapped app icon, which carries the same shared name as this screen: the icon grows
    # into the screen and back into the icon, Material's container transform; the launcher stays beneath.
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
        changed = number(176, 8)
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
    # A sound's row, as blob/upload.rs lays it out: the writing it belongs to. A writing has a sound when a row here
    # names it, so that is kept in one place only.
    record "upload" {
        size = 1304
        writing = number(1112, 8)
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
    state "pages" {
        value = []
    }
    state "batch" {
        value = []
    }
    state "made" {
        value = 0
    }
    state "loaded" {
        value = false
    }
    state "uploads" {
        value = []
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
        launch {
            name = "send"
            steps = "send"
        }
        launch {
            name = "send_logs"
            steps = "send_logs"
        }
        set {
            name = "pages"
            value = []
        }
        call {
            name = "table.read"
            table = "api.lyrics.uploads"
            as = "upload"
            into = "uploads"
        }
        call {
            name = "table.read"
            table = "api.lyrics.writings"
            as = "writing"
            into = "batch"
        }
        set {
            name = "pages"
            value = append(pages, batch)
        }
        set {
            name = "loaded"
            value = true
        }
        # Logged as EVENT_SCREEN_OPENED (100). The row goes through the device's queue, so it reaches the server once online.
        call {
            name = "table.append"
            table = "api.lyrics.logs"
            body = record("log", { sent = now(), event = 100, screen = 1, count = size(pages[0]) })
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
                                    body = record("log", { sent = now(), event = 109, level = 13, status = 412, screen = 1, writing = queued_writing[0].id })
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
        shared_bounds = "app_lyrics"
        resize_mode = "remeasure_to_bounds"
        fill_max_size = true
        wrap_content_width = "center"
        width_in_max = "expanded"
        fill_max_width = true
        top_app_bar {
            title = ""
            actions {
                icon_button {
                    icon = "Sync"
                    description = "Sync with the server"
                    on_click {
                        navigate {
                            screen = "lyrics/sync"
                        }
                    }
                }
                icon_button {
                    icon = "Add"
                    description = "New song"
                    # The new writing takes the next row, so its page grows out of this button.
                    shared_bounds = loaded ? "writing_${size(pages[0]) + 1}" : ""
                    resize_mode = "remeasure_to_bounds"
                    on_click {
                        # The new writing is this device's at once. Its id here is its row in the list, the count and one, as a table
                        # numbers its rows; the sender posts its row, and the server's answer gives its id there.
                        call {
                            name = "table.size"
                            table = "api.lyrics.writings"
                            into = "held_size"
                        }
                        set {
                            name = "made"
                            value = floor(held_size / 297344) + 1
                        }
                        call {
                            name = "table.append"
                            table = "api.lyrics.writings"
                            body = record("writing", { created = now() })
                        }
                        call {
                            name = "table.append"
                            table = "api.lyrics.queue"
                            body = record("queued", { method = "POST", url = "${api_url()}/api/lyrics/writings", table = "api.lyrics.writings", row = made - 1, row_size = 297344, writing = made })
                        }
                        launch {
                            name = "send"
                            steps = "send"
                        }
                        navigate {
                            screen = "lyrics/write"
                            a = made
                        }
                        # Logged as EVENT_WRITING_ADDED (101).
                        call {
                            name = "table.append"
                            table = "api.lyrics.logs"
                            body = record("log", { sent = now(), event = 101, screen = 1 })
                        }
                        launch {
                            name = "send_logs"
                            steps = "send_logs"
                        }
                    }
                }
            }
        }

        # The writings as a quiet list of type: each one its title and how it goes, no boxes. The next 20 come when the
        # end of the list is reached.
        lazy_column {
            fill_max_size = true
            padding_start = 28
            padding_end = 28

            text {
                value = "Songs"
                font = "${api_url()}/lyrics/newsreader.ttf"
                fallback_fonts = fallbacks
                font_size = 36
                line_height = 44
                padding_bottom = 20
            }
            if {
                when = loaded && size(pages[0]) == 0
                text {
                    value = "Nothing written yet."
                    font = "${api_url()}/lyrics/newsreader.ttf"
                    fallback_fonts = fallbacks
                    font_size = 18
                    color = "on_surface_variant"
                }
            }
            for {
                over = loaded ? pages : []
                as = "page"
            for {
                over = reverse(range(0, size(page)))
                as = "i"
            if {
                when = page[i].removed == 0
            for {
                over = [page[i]]
                as = "w"
                column {
                    key = "writing_${i}"
                    # The row becomes the writing's page when opened: the page carries the same name.
                    shared_bounds = "writing_${i + 1}"
                    resize_mode = "remeasure_to_bounds"
                    fill_max_width = true
                    padding_vertical = 18
                    spaced_by = 4
                    on_click {
                        navigate {
                            screen = "lyrics/write"
                            a = i + 1
                        }
                        # Logged as EVENT_WRITING_OPENED (102). The row goes through the device's queue, so it reaches the server once online.
                        call {
                            name = "table.append"
                            table = "api.lyrics.logs"
                            body = record("log", { sent = now(), event = 102, screen = 1, writing = w.id })
                        }
                        launch {
                            name = "send_logs"
                            steps = "send_logs"
                        }
                    }
                    row {
                        fill_max_width = true
                        vertical_align = "center"
                        spaced_by = 8
                        text {
                            weight = 1
                            value = w.title != "" ? w.title : w.lines > 0 ? w.first_line : "Untitled"
                            # Shown as the first line, it moves to the first line of the opened page.
                            shared_bounds = w.title == "" && w.lines > 0 ? "line_${i + 1}" : ""
                            resize_mode = "scale_to_bounds"
                            font = "${api_url()}/lyrics/newsreader.ttf"
                            fallback_fonts = fallbacks
                            font_size = 22
                            line_height = 30
                            max_lines = 1
                        }
                        if {
                            when = find(uploads, "writing", i + 1) >= 0
                            icon {
                                name = "MusicNote"
                                description = "Has a sound"
                                size = 18
                                tint = "on_surface_variant"
                            }
                        }
                    }
                    if {
                        when = (w.title != "" ? w.lines > 0 : w.lines > 1)
                        text {
                            value = w.title != "" ? (w.lines > 1 ? "${w.first_line} / ${w.second_line}" : w.first_line) : w.second_line
                            font = "${api_url()}/lyrics/newsreader.ttf"
                            fallback_fonts = fallbacks
                            font_size = 16
                            line_height = 22
                            color = "on_surface_variant"
                            max_lines = 1
                        }
                    }
                }
                divider {
                    key = "divider_${i}"
                }
            }
            }
            }
            }
        }
    }
}
