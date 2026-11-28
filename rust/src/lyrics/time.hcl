screen "lyrics/time" {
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
    # The page colours the reader chose, kept on the device: grey, or black and white.
    state "theme" {
        value = "neutral"
        local = true
        key = "lyrics.theme"
    }
    arg "writing" {}
    # The rows the server keeps, as blob/*.rs lays them out. A part is one word of the writing, with when it is sung.
    record "writing" {
        size = 297344
        id = number(64, 8)
        created = number(184, 8)
        version = number(168, 8)
        sections = number(104, 2)
        lines = number(106, 2)
        parts = number(108, 2)
        title = text(128, 36)
    }
    record "section" {
        size = 8
        job = number(0, 1)
        stability = number(1, 1)
    }
    record "line" {
        size = 256
        section = number(0, 1)
        first_part = number(8, 2)
        parts = number(10, 2)
        text = text(56, 200)
    }
    record "part" {
        size = 80
        language = number(0, 4)
        start_ms = number(4, 4)
        end_ms = number(8, 4)
        text = text(24, 56)
    }
    # A write this device has made and not yet got to the server, in the order made: what to send and where. A POST
    # points at its row, table and row number, as a write-ahead log points at data rather than copying it; a PUT is
    # one piece of a kept file.
    # A sound's row, as blob/upload.rs lays it out: the writing it belongs to, its size, the name its file is kept
    # under here and on the server (a UUID this device made and the file's ending), and the name the user's file had.
    record "upload" {
        size = 1304
        writing = number(1112, 8)
        bytes = number(72, 8)
        name = text(1128, 48)
        original = text(1176, 128)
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
    # One block per word: its slot in the part table, its text and its times.
    state "blocks" {
        value = []
    }
    state "n" {
        value = 0
    }
    state "uploads" {
        value = []
    }
    state "sound_file" {
        value = ""
    }
    state "sound_name" {
        value = ""
    }
    state "picked_name" {
        value = ""
    }
    state "sound" {
        value = ""
    }
    state "picked_file" {
        value = null
    }
    state "loaded" {
        value = false
    }
    state "error_status" {
        value = 0
    }
    state "tip_seen" {
        value = false
    }
    state "jobs" {
        value = ["Intro", "Verse", "Pre-chorus", "Chorus", "Post-chorus", "Bridge", "Instrumental", "Outro"]
    }
    # The line on screen, and whether the sound chooses it.
    state "cur" {
        value = 0
    }
    state "follow" {
        value = true
    }
    # The width the words have, and each word's width at full size: a word wider than the room is set smaller, only
    # as much as it needs, never under 12.
    state "width" {
        value = 334
    }
    state "widths" {
        value = []
    }
    # The word being sung, so the rows scroll to it as the sound moves on.
    state "bar_width" {
        value = 200
    }
    state "sung" {
        value = -1
    }
    # The word tapped last and still open: the next tap ends it, a second tap on it ends it.
    state "last_tapped" {
        value = -1
    }
    # The word under a finger, and which of its values the finger is on: "word" moves both, "start" or "end" one.
    state "drag_index" {
        value = -1
    }
    state "drag_which" {
        value = ""
    }
    state "drag_start" {
        value = 0
    }
    state "drag_end" {
        value = 0
    }
    state "drag_acc" {
        value = 0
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
        set {
            name = "blocks"
            value = []
        }
        set {
            name = "n"
            value = 0
        }
        for {
            over = parts
            as = "part"
            set {
                name = "blocks"
                value = append(blocks, { slot = n, text = part.text, start_ms = part.start_ms, end_ms = part.end_ms })
            }
            set {
                name = "n"
                value = n + 1
            }
        }
        # The login the device holds for this server, as the reader's login box saved it: one line per site,
        # "address\trealm\tpath\tusername:password".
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
        # The sound: this writing's row in the device's uploads table says the name its file is kept under and the
        # name the user's file had. The kept file plays. With the row but no file (a sound added on another device,
        # known here since the last Sync), signed in and online, the server's is fetched into it; a fetch that is not
        # the row's size is thrown away.
        set {
            name = "sound"
            value = ""
        }
        set {
            name = "sound_file"
            value = ""
        }
        set {
            name = "sound_name"
            value = ""
        }
        call {
            name = "table.read"
            table = "api.lyrics.uploads"
            as = "upload"
            into = "uploads"
        }
        set {
            name = "sound_at"
            value = find(uploads, "writing", writing)
        }
        if {
            when = sound_at >= 0
            set {
                name = "sound_file"
                value = uploads[sound_at].name
            }
            set {
                name = "sound_name"
                value = uploads[sound_at].original
            }
            call {
                name = "file.size"
                file = sound_file
                into = "sound_size"
            }
            if {
                when = sound_size <= 0 && online() && login != ""
                call {
                    name = "http.file"
                    basic = login
                    url = "${api_url()}/api/lyrics/files/${writings[0].id}"
                    file = sound_file
                    into = "sound_size"
                    or = 0
                }
                if {
                    when = sound_size != uploads[sound_at].bytes
                    call {
                        name = "file.cut"
                        file = sound_file
                        size = 0
                    }
                    set {
                        name = "sound_size"
                        value = 0
                    }
                }
            }
            if {
                when = sound_size > 0
                call {
                    name = "file.url"
                    file = sound_file
                    into = "sound"
                }
            }
        }
        set {
            name = "loaded"
            value = true
        }
        launch {
            name = "send"
            steps = "send"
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
                                    body = record("log", { sent = now(), event = 109, level = 13, status = 412, screen = 4, writing = queued_writing[0].id })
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
            title = loaded && size(writings) > 0 ? writings[0].title : ""
            back = true
        }
        column {
            fill_max_size = true
            padding_horizontal = 28
            # Four times a second while the sound plays and follows: the line on screen is the last one whose first
            # word has started.
            effect {
                keys = [floor(audio_position() * 4)]
                if {
                    when = follow && audio_playing()
                    for {
                        over = range(0, size(lines))
                        as = "li"
                        if {
                            when = lines[li].parts > 0 && blocks[lines[li].first_part].start_ms > 0 && blocks[lines[li].first_part].start_ms <= audio_position() * 1000
                            set {
                                name = "cur"
                                value = li
                            }
                        }
                    }
                    for {
                        over = range(lines[cur].first_part, min(lines[cur].first_part + lines[cur].parts, size(blocks)))
                        as = "k"
                        if {
                            when = k != sung && blocks[k].end_ms > blocks[k].start_ms && audio_position() * 1000 >= blocks[k].start_ms && audio_position() * 1000 < blocks[k].end_ms
                            set {
                                name = "sung"
                                value = k
                            }
                            # The word before stays in view above, as a lyric view keeps the line before.
                            scroll_to {
                                list = "words"
                                index = max(0, k - lines[cur].first_part - 2)
                            }
                        }
                    }
                }
            }
            # The transport: play or pause, where the sound is, a line to drag along it; or the way to add a sound.
            if {
                when = sound != ""
                # The player, as a music app lays it out: the line across, the times under its ends, the transport
                # centred beneath with five seconds back and forward to hear a word again.
                column {
                    fill_max_width = true
                    constraints {
                        fill_max_width = true
                        height = 24
                        into = "bar_width"
                        drag = "horizontal"
                        on_drag {
                            call {
                                name = "audio.seek"
                                seconds = max(0, min(audio_duration(), audio_position() + delta_x / bar_width * audio_duration()))
                            }
                        }
                        box {
                            offset_y = 11
                            fill_max_width = true
                            height = 2
                            background = "outline_variant"
                        }
                        box {
                            offset_y = 11
                            width = audio_duration() > 0 ? bar_width * audio_position() / audio_duration() : 0
                            height = 2
                            background = "on_surface"
                        }
                        box {
                            offset_x = (audio_duration() > 0 ? bar_width * audio_position() / audio_duration() : 0) - 4
                            offset_y = 8
                            width = 8
                            height = 8
                            shape = "rounded:4"
                            background = "on_surface"
                        }
                    }
                    row {
                        fill_max_width = true
                        text {
                            value = "${floor(audio_position() / 60)}:${floor(audio_position()) - floor(audio_position() / 60) * 60 < 10 ? "0" : ""}${floor(audio_position()) - floor(audio_position() / 60) * 60}"
                            style = "label_medium"
                            color = "on_surface_variant"
                        }
                        text {
                            weight = 1
                            value = sound_name
                            style = "label_medium"
                            color = "on_surface_variant"
                            text_align = "center"
                            max_lines = 1
                            padding_horizontal = 12
                        }
                        text {
                            value = "${floor(audio_duration() / 60)}:${floor(audio_duration()) - floor(audio_duration() / 60) * 60 < 10 ? "0" : ""}${floor(audio_duration()) - floor(audio_duration() / 60) * 60}"
                            style = "label_medium"
                            color = "on_surface_variant"
                        }
                    }
                    row {
                        fill_max_width = true
                        arrangement = "center"
                        align = "center"
                        spaced_by = 16
                        icon_button {
                            icon = "Replay5"
                            description = "Back five seconds"
                            on_click {
                                call {
                                    name = "audio.seek"
                                    seconds = max(0, min(audio_duration(), audio_position() - 5))
                                }
                            }
                        }
                        icon_button {
                            icon = audio_playing() ? "Pause" : "PlayArrow"
                            description = audio_playing() ? "Pause" : "Play"
                            on_click {
                                if {
                                    when = audio_playing()
                                    call {
                                        name = "audio.pause"
                                    }
                                    else {
                                        call {
                                            name = "audio.play"
                                            url = sound
                                        }
                                        set {
                                            name = "follow"
                                            value = true
                                        }
                                    }
                                }
                            }
                        }
                        icon_button {
                            icon = "Forward5"
                            description = "Forward five seconds"
                            on_click {
                                call {
                                    name = "audio.seek"
                                    seconds = max(0, min(audio_duration(), audio_position() + 5))
                                }
                            }
                        }
                    }
                }
                else {
                    row {
                        fill_max_width = true
                        padding_vertical = 12
                        vertical_align = "center"
                        spaced_by = 16
                        icon {
                            name = "MusicNote"
                            tint = "on_surface_variant"
                        }
                        text {
                            value = "Add a sound"
                            style = "title_small"
                            on_click {
                                pick_file {
                                    type = "audio"
                                    file_into = "picked_file"
                                    name_into = "picked_name"
                                }
                                if {
                                    when = picked_file != null
                                    set {
                                        name = "picked_ending"
                                        value = lower(last(split(picked_name, ".")))
                                    }
                                    if {
                                        when = !contains(picked_name, ".") || index_of(["mp3", "m4a", "wav", "ogg", "flac", "aac"], picked_ending) < 0
                                        snackbar {
                                            text = "That file is not a sound this app takes. Pick an mp3, m4a, wav, ogg, flac or aac file."
                                        }
                                        else {
                                            # The file is kept under a name this app makes, a new UUID and the file's own ending
                                            # from the list above, never the name it had (OWASP file upload); that name is kept
                                            # as data in the sound's row. The server keeps it under the same name.
                                            set {
                                                name = "sound_file"
                                                value = "${uuid()}.${picked_ending}"
                                            }
                                            set {
                                                name = "sound_name"
                                                value = picked_name
                                            }
                                            # Kept on this device a piece at a time, it plays at once; each piece is queued for
                                            # the server, which takes the ones it lacks.
                                            call {
                                                name = "file.keep"
                                                file = sound_file
                                                body = picked_file
                                                into = "sound_size"
                                            }
                                            call {
                                                name = "table.update"
                                                table = "api.lyrics.uploads"
                                                as = "upload"
                                                into = "held"
                                                update = bytes_join([rows_without(held, "writing", writing), record("upload", { writing = writing, bytes = sound_size, name = sound_file, original = picked_name })])
                                            }
                                            for {
                                                over = range(0, floor((sound_size + 1048575) / 1048576))
                                                as = "piece"
                                                call {
                                                    name = "table.append"
                                                    table = "api.lyrics.queue"
                                                    body = record("queued", { method = "PUT", url = "${api_url()}/api/lyrics/files/{id}", writing = writing, piece = piece, total = sound_size, file = sound_file, original = picked_name })
                                                }
                                            }
                                            call {
                                                name = "file.url"
                                                file = sound_file
                                                into = "sound"
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        text {
                            weight = 1
                            value = "The words are timed to a sound. Add one to begin."
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
            }
            if {
                when = loaded && size(lines) == 0
                flow_row {
                    fill_max_width = true
                    padding_top = 24
                    text {
                        value = sound == "" ? "No words yet. Write them first." : "No words yet. Write them first, or "
                        style = "body_medium"
                        color = "on_surface_variant"
                    }
                    # The sound's own words, pulled into the writing: timed from its SYLT frame, plain from USLT.
                    if {
                        when = sound != ""
                        text {
                            value = "take the sound's own."
                            style = "body_medium"
                            underline_words = [0, 1, 2, 3]
on_click {
                                set {
                                    name = "error_status"
                                    value = 0
                                }
                                call {
                                    name = "http.post"
                                    basic = login
                                    url = "${api_url()}/api/lyrics/files/${writings[0].id}/words"
                                    body = ""
                                    error_into = "error"
                                    or = ""
                                }
                                # Then the writing's rows again, as the load reads them: the server now has the words.
                                if {
                                    when = error_status == 0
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
                                    set {
                                        name = "blocks"
                                        value = []
                                    }
                                    set {
                                        name = "n"
                                        value = 0
                                    }
                                    for {
                                        over = parts
                                        as = "part"
                                        set {
                                            name = "blocks"
                                            value = append(blocks, { slot = n, text = part.text, start_ms = part.start_ms, end_ms = part.end_ms })
                                        }
                                        set {
                                            name = "n"
                                            value = n + 1
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = loaded && size(lines) > 0
                if {
                    when = !tip_seen && sound != ""
                    surface {
                        fill_max_width = true
                        shape = "large"
                        color = "surface_container_high"
                        margin_top = 12
                        row {
                            fill_max_width = true
                            item_align = "center"
                            padding_start = 20
                            padding_end = 4
                            padding_vertical = 12
                            column {
                                weight = 1
                                spaced_by = 2
                                text {
                                    value = "Play, and tap each word as it is sung."
                                    style = "title_small"
                                }
                                text {
                                    value = "Drag a word to move it. Drag a time to change it."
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
                # Which line this is, and the way to the others.
                row {
                    fill_max_width = true
                    padding_top = 12
                    align = "center"
                    text {
                        weight = 1
                        value = "${size(sections) > lines[cur].section && sections[lines[cur].section].job > 0 ? jobs[sections[lines[cur].section].job - 1] : "Part ${lines[cur].section + 1}"}  ·  line ${cur + 1} of ${size(lines)}"
                        style = "label_medium"
                        color = "on_surface_variant"
                    }
                    icon_button {
                        icon = "ChevronLeft"
                        description = "Previous line"
                        enabled = cur > 0
                        on_click {
                            set {
                                name = "follow"
                                value = false
                            }
                            set {
                                name = "cur"
                                value = cur - 1
                            }
                        }
                    }
                    icon_button {
                        icon = "ChevronRight"
                        description = "Next line"
                        enabled = cur < size(lines) - 1
                        on_click {
                            set {
                                name = "follow"
                                value = false
                            }
                            set {
                                name = "cur"
                                value = cur + 1
                            }
                        }
                    }
                }
                # The line's words, stacked and centred, each lit while it is sung, with its times under it. A word not
                # yet timed is dim. Dragging the word nudges it a little and moves its times; dragging a time moves that
                # time alone.
                measure {
                    on_measure {
                        set {
                            name = "widths"
                            value = []
                        }
                        for {
                            over = it
                            as = "m"
                            set {
                                name = "widths"
                                value = append(widths, m.width)
                            }
                        }
                    }
                    for {
                        over = range(lines[cur].first_part, min(lines[cur].first_part + lines[cur].parts, size(blocks)))
                        as = "k"
                        text {
                            value = blocks[k].text
                            font = "${api_url()}/lyrics/newsreader.ttf"
                            font_size = 28
                            line_height = 40
                            max_lines = 1
                        }
                    }
                }
                constraints {
                    fill_max_width = true
                    weight = 1
                    into = "width"
                lazy_column {
                    name = "words"
                    fill_max_size = true
                    padding_bottom = 96
                    for {
                        over = range(lines[cur].first_part, min(lines[cur].first_part + lines[cur].parts, size(blocks)))
                        as = "k"
                        column {
                            key = "${k}"
                            fill_max_width = true
                            align = "center"
                            padding_top = k == lines[cur].first_part ? 28 : 12
                            padding_bottom = 12
                            text {
                                offset_x = drag_index == k && drag_which == "word" ? max(-16, min(16, drag_acc / 4)) : 0
                                value = blocks[k].text
                                font = "${api_url()}/lyrics/newsreader.ttf"
                                font_size = size(widths) > k - lines[cur].first_part && widths[k - lines[cur].first_part] > width ? max(12, floor(28 * width / widths[k - lines[cur].first_part])) : 28
                                line_height = 40
                                max_lines = 1
                                color = audio_position() * 1000 >= blocks[k].start_ms && audio_position() * 1000 < blocks[k].end_ms ? "on_surface" : "on_surface@0.45"
                                # A tap on the word tapped last ends it here; on any other word it starts the word here and ends the one tapped last.
                                on_click {
                                    if {
                                        when = sound != ""
                                        for {
                                            over = [floor(audio_position() * 1000)]
                                            as = "at"
                                            if {
                                                when = last_tapped == k
                                                set {
                                                    name = "blocks"
                                                    value = set_at(blocks, k, put(blocks[k], "end_ms", max(blocks[k].start_ms + 100, at)))
                                                }
                                                call {
                                                    name = "table.update"
                                                    table = "api.lyrics.writings.${writing}.parts"
                                                    as = "part"
                                                    into = "held_rows"
                                                    update = rows_put(held_rows, k, "end_ms", blocks[k].end_ms)
                                                }
                                                call {
                                                    name = "table.append"
                                                    table = "api.lyrics.queue"
                                                    body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${k}/end_ms?value=${url_encode(blocks[k].end_ms)}", writing = writing })
                                                }
                                                launch {
                                                    name = "send"
                                                    steps = "send"
                                                }
                                                set {
                                                    name = "last_tapped"
                                                    value = -1
                                                }
                                                else {
                                                    # The word tapped last ends here.
                                                    if {
                                                        when = last_tapped != -1 && last_tapped != k && blocks[last_tapped].start_ms < at
                                                        set {
                                                            name = "blocks"
                                                            value = set_at(blocks, last_tapped, put(blocks[last_tapped], "end_ms", at))
                                                        }
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.parts"
                                                            as = "part"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, last_tapped, "end_ms", at)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${last_tapped}/end_ms?value=${url_encode(at)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                    }
                                                    if {
                                                        when = blocks[k].end_ms != 0
                                                        call {
                                                            name = "table.update"
                                                            table = "api.lyrics.writings.${writing}.parts"
                                                            as = "part"
                                                            into = "held_rows"
                                                            update = rows_put(held_rows, k, "end_ms", 0)
                                                        }
                                                        call {
                                                            name = "table.append"
                                                            table = "api.lyrics.queue"
                                                            body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${k}/end_ms?value=${url_encode(0)}", writing = writing })
                                                        }
                                                        launch {
                                                            name = "send"
                                                            steps = "send"
                                                        }
                                                    }
                                                    set {
                                                        name = "blocks"
                                                        value = set_at(blocks, k, put(put(blocks[k], "start_ms", at), "end_ms", 0))
                                                    }
                                                    call {
                                                        name = "table.update"
                                                        table = "api.lyrics.writings.${writing}.parts"
                                                        as = "part"
                                                        into = "held_rows"
                                                        update = rows_put(held_rows, k, "start_ms", at)
                                                    }
                                                    call {
                                                        name = "table.append"
                                                        table = "api.lyrics.queue"
                                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${k}/start_ms?value=${url_encode(at)}", writing = writing })
                                                    }
                                                    launch {
                                                        name = "send"
                                                        steps = "send"
                                                    }
                                                    set {
                                                        name = "last_tapped"
                                                        value = k
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                drag = "horizontal"
                                on_drag_start {
                                    set {
                                        name = "drag_index"
                                        value = k
                                    }
                                    set {
                                        name = "drag_which"
                                        value = "word"
                                    }
                                    set {
                                        name = "drag_start"
                                        value = blocks[k].start_ms
                                    }
                                    set {
                                        name = "drag_end"
                                        value = blocks[k].end_ms
                                    }
                                    set {
                                        name = "drag_acc"
                                        value = 0
                                    }
                                    set {
                                        name = "follow"
                                        value = false
                                    }
                                }
                                on_drag {
                                    set {
                                        name = "drag_acc"
                                        value = drag_acc + delta_x
                                    }
                                    # A word with no time yet has nothing to move.
                                    if {
                                        when = drag_start > 0 || drag_end > drag_start
                                    for {
                                        over = [max(0, drag_start + round(drag_acc))]
                                        as = "moved"
                                        set {
                                            name = "blocks"
                                            value = set_at(blocks, drag_index, put(put(blocks[drag_index], "start_ms", moved), "end_ms", drag_end > drag_start ? moved + drag_end - drag_start : 0))
                                        }
                                    }
                                    }
                                }
                                on_drag_end {
                                    if {
                                        when = drag_start > 0 || drag_end > drag_start
                                    call {
                                        name = "table.update"
                                        table = "api.lyrics.writings.${writing}.parts"
                                        as = "part"
                                        into = "held_rows"
                                        update = rows_put(held_rows, drag_index, "start_ms", blocks[drag_index].start_ms)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${drag_index}/start_ms?value=${url_encode(blocks[drag_index].start_ms)}", writing = writing })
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
                                        update = rows_put(held_rows, drag_index, "end_ms", blocks[drag_index].end_ms)
                                    }
                                    call {
                                        name = "table.append"
                                        table = "api.lyrics.queue"
                                        body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${drag_index}/end_ms?value=${url_encode(blocks[drag_index].end_ms)}", writing = writing })
                                    }
                                    launch {
                                        name = "send"
                                        steps = "send"
                                    }
                                    }
                                    set {
                                        name = "drag_index"
                                        value = -1
                                    }
                                }
                            }
                            if {
                                when = blocks[k].start_ms > 0 || blocks[k].end_ms > blocks[k].start_ms
                                row {
                                    spaced_by = 6
                                    vertical_align = "center"
                                    height = 24
                                    text {
                                        value = "${floor((blocks[k].start_ms) / 60000)}:${floor((blocks[k].start_ms) / 1000) - floor((blocks[k].start_ms) / 60000) * 60 < 10 ? "0" : ""}${floor((blocks[k].start_ms) / 1000) - floor((blocks[k].start_ms) / 60000) * 60}.${floor((blocks[k].start_ms) / 100) - floor((blocks[k].start_ms) / 1000) * 10}"
                                        style = "label_medium"
                                        color = drag_index == k && drag_which == "start" ? "on_surface" : "on_surface_variant"
                                        padding_vertical = 4
                                        drag = "horizontal"
                                        on_drag_start {
                                            set {
                                                name = "drag_index"
                                                value = k
                                            }
                                            set {
                                                name = "drag_which"
                                                value = "start"
                                            }
                                            set {
                                                name = "drag_start"
                                                value = blocks[k].start_ms
                                            }
                                            set {
                                                name = "drag_end"
                                                value = blocks[k].end_ms
                                            }
                                            set {
                                                name = "drag_acc"
                                                value = 0
                                            }
                                            set {
                                                name = "follow"
                                                value = false
                                            }
                                        }
                                        on_drag {
                                            set {
                                                name = "drag_acc"
                                                value = drag_acc + delta_x
                                            }
                                            for {
                                                over = [max(0, min(drag_end - 100, drag_start + round(drag_acc)))]
                                                as = "moved"
                                                set {
                                                    name = "blocks"
                                                    value = set_at(blocks, drag_index, put(blocks[drag_index], "start_ms", moved))
                                                }
                                            }
                                        }
                                        on_drag_end {
                                            call {
                                                name = "table.update"
                                                table = "api.lyrics.writings.${writing}.parts"
                                                as = "part"
                                                into = "held_rows"
                                                update = rows_put(held_rows, drag_index, "start_ms", blocks[drag_index].start_ms)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${drag_index}/start_ms?value=${url_encode(blocks[drag_index].start_ms)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            set {
                                                name = "drag_index"
                                                value = -1
                                            }
                                        }
                                    }
                                    text {
                                        value = "–"
                                        style = "label_medium"
                                        color = "on_surface_variant"
                                    }
                                    text {
                                        value = blocks[k].end_ms > blocks[k].start_ms ? "${floor((blocks[k].end_ms) / 60000)}:${floor((blocks[k].end_ms) / 1000) - floor((blocks[k].end_ms) / 60000) * 60 < 10 ? "0" : ""}${floor((blocks[k].end_ms) / 1000) - floor((blocks[k].end_ms) / 60000) * 60}.${floor((blocks[k].end_ms) / 100) - floor((blocks[k].end_ms) / 1000) * 10}" : "–"
                                        style = "label_medium"
                                        color = drag_index == k && drag_which == "end" ? "on_surface" : "on_surface_variant"
                                        padding_vertical = 4
                                        drag = "horizontal"
                                        on_drag_start {
                                            set {
                                                name = "drag_index"
                                                value = k
                                            }
                                            set {
                                                name = "drag_which"
                                                value = "end"
                                            }
                                            set {
                                                name = "drag_start"
                                                value = blocks[k].start_ms
                                            }
                                            set {
                                                name = "drag_end"
                                                value = blocks[k].end_ms
                                            }
                                            set {
                                                name = "drag_acc"
                                                value = 0
                                            }
                                            set {
                                                name = "follow"
                                                value = false
                                            }
                                        }
                                        on_drag {
                                            set {
                                                name = "drag_acc"
                                                value = drag_acc + delta_x
                                            }
                                            for {
                                                over = [max(drag_start + 100, drag_end + round(drag_acc))]
                                                as = "moved"
                                                set {
                                                    name = "blocks"
                                                    value = set_at(blocks, drag_index, put(blocks[drag_index], "end_ms", moved))
                                                }
                                            }
                                        }
                                        on_drag_end {
                                            call {
                                                name = "table.update"
                                                table = "api.lyrics.writings.${writing}.parts"
                                                as = "part"
                                                into = "held_rows"
                                                update = rows_put(held_rows, drag_index, "end_ms", blocks[drag_index].end_ms)
                                            }
                                            call {
                                                name = "table.append"
                                                table = "api.lyrics.queue"
                                                body = record("queued", { method = "PATCH", url = "${api_url()}/api/lyrics/writings/{id}/parts/${drag_index}/end_ms?value=${url_encode(blocks[drag_index].end_ms)}", writing = writing })
                                            }
                                            launch {
                                                name = "send"
                                                steps = "send"
                                            }
                                            set {
                                                name = "drag_index"
                                                value = -1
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
