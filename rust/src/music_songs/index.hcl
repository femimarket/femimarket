screen "music_songs" {
    seed = "#E91E63"
    transition {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 600
    }
    state "query" {
        value = ""
    }
    state "skip" {
        value = 0
    }
    state "searched" {
        value = ""
    }
    state "results" {
        value = []
    }
    state "page" {
        value = []
    }
    state "answer" {
        value = null
    }
    state "song" {
        value = null
    }
    state "like" {
        value = null
    }
    state "more" {
        value = false
    }
    state "more_header" {
        value = ""
    }
    state "rated" {
        value = ""
    }
    state "rating_error" {
        value = ""
    }
    state "loading" {
        value = true
    }
    state "attempt" {
        value = 0
    }
    state "playing" {
        value = 0
        local = true
        key = "ui.music_songs.playing"
    }
    state "playing_name" {
        value = ""
        local = true
        key = "ui.music_songs.playing_name"
    }
    state "playing_image" {
        value = ""
        local = true
        key = "ui.music_songs.playing_image"
    }
    # The username of the login the reader's dialog saved for this server, read from the saved text: one line per
    # site, "origin\trealm\tpath\tusername:password"; "" when none.
    state "username" {
        value = ""
    }
    load {
        for {
            over = split(kept("http.basic"), "\n")
            as = "saved"
            if {
                when = starts_with(saved, "${api_url()}\t")
                set {
                    name = "username"
                    value = split(split(saved, "\t")[3], ":")[0]
                }
            }
        }
        if {
            when = audio_duration() == 0
            set {
                name = "playing"
                value = 0
            }
        }
    }
    // The server's rows, as its blob files lay them out.
    record "song" {
        size = 4416
        name = text(64, 128)
        project = text(192, 64)
        genre = text(256, 32)
        lyrics = text(288, 4096)
        image = text(4384, 32)
    }
    record "search_hit" {
        size = 256
        id = number(64, 8)
        field = number(127, 1)
        snippet = text(128, 128)
    }
    record "like" {
        size = 1
        rating = number(0, 1)
    }
    record "log" {
        size = 640
        song = number(80, 8)
        kind = number(102, 1)
        query = text(160, 256)
    }

    state "matched" {
        value = ["", "lyrics", "name", "project", "genre"]
    }

    load {
        call {
            name = "http.post"
            url = "${api_url()}/api/music-songs/log"
            body = record("log", { song = 0, kind = 10, query = "" })
            or = ""
        }
    }

    // Typing (debounced), trying again or showing more reads one page and its more header: Search rows (256 bytes:
    // song id at 64, field at 127, line at 128) for typed text, Song rows (4,416 bytes: name at 64, project at 192,
    // genre at 256, lyrics at 288, image name at 4384) for an empty box. Then each song's rating (one byte), and
    // for typed text its Song row. Its audio link carries the login name as key when this page logged in itself, since
    // the audio player cannot send the login; when the browser asked for the login, the browser sends it with the song.
    effect {
        keys = [query, attempt, skip]
        busy = "loading"
        // A new search starts from its first page: setting skip back to 0 runs this again from the top.
        if {
            when = query != searched
            set {
                name = "searched"
                value = query
            }
            set {
                name = "skip"
                value = 0
            }
        }
        wait {
            millis = skip == 0 ? 300 : 0
        }
        set {
            name = "page"
            value = []
        }
        set {
            name = "more"
            value = false
        }
        if {
            when = skip == 0
            set {
                name = "results"
                value = []
            }
        }
        if {
            when = query == ""
            call {
                name = "http.bytes"
                url = "${api_url()}/api/music-songs/list"
                skip = skip
                header = "more"
                header_into = "more_header"
                as = "song"
                into = "answer"
            }
            for {
                over = range(0, size(answer))
                as = "i"
                set {
                    name = "page"
                    value = append(page, { id = skip + i + 1, field = 0, snippet = first(split(answer[i].lyrics, "\n")), song = answer[i] })
                }
            }
            else {
                call {
                    name = "http.bytes"
                    url = "${api_url()}/api/music-songs/search"
                    q = query
                    skip = skip
                    header = "more"
                    header_into = "more_header"
                    as = "search_hit"
                    into = "answer"
                }
                for {
                    over = range(0, size(answer))
                    as = "i"
                    set {
                        name = "page"
                        value = append(page, { id = answer[i].id, field = answer[i].field, snippet = answer[i].snippet })
                    }
                }
            }
        }
        set {
            name = "more"
            value = more_header == "true"
        }
        for {
            over = range(0, size(page))
            as = "i"
            call {
                name = "http.bytes"
                url = "${api_url()}/api/music-songs/like/${page[i].id}"
                as = "like"
                into = "like"
            }
            if {
                when = query == ""
                set {
                    name = "results"
                    value = append(results, merge(obj(page[i]), { rating = like[0].rating }))
                }
                else {
                    call {
                        name = "http.bytes"
                        url = "${api_url()}/api/music-songs/song/${page[i].id}"
                        as = "song"
                        into = "song"
                    }
                    set {
                        name = "results"
                        value = append(results, merge(obj(page[i]), { song = song[0], rating = like[0].rating }))
                    }
                }
            }
        }
        if {
            when = query != "" && skip == 0
            call {
                name = "http.post"
                url = "${api_url()}/api/music-songs/log"
                body = record("log", { song = 0, kind = 11, query = query })
                or = ""
            }
        }
    }

    scaffold {
        top_app_bar {
            title = "Songs"
            back = back_count() > 1
            actions {
                icon_button {
                    icon = "Add"
                    description = "Upload a song"
                    on_click {
                        call {
                            name = "http.post"
                            url = "${api_url()}/api/music-songs/log"
                            body = record("log", { song = 0, kind = 16, query = "" })
                            or = ""
                        }
                        navigate {
                            screen = "music_new_song"
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            search_bar {
                into = "query"
                placeholder = "Search songs"
                description = "Search lyrics, names, projects and genres"
                fill_max_width = true
                padding_start = 16
                padding_end = 16
                padding_top = 8
                padding_bottom = 8
            }
            if {
                when = error != ""
                column {
                    padding = 16
                    spaced_by = 8
                    text {
                        value = error
                        color = "error"
                        style = "body_medium"
                    }
                    // Trying again helps only when no answer came or the server itself failed; a 4xx answer
                    // says what to change instead.
                    if {
                        when = error_status == 0 || error_status >= 500
                        button {
                            label = "Try again"
                            on_click {
                                set {
                                    name = "attempt"
                                    value = attempt + 1
                                }
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/music-songs/log"
                                    body = record("log", { song = 0, kind = 17, query = query })
                                    or = ""
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = error == "" && loading && skip == 0
                progress {
                    fill_max_width = true
                }
                text {
                    value = query == "" ? "Loading songs…" : "Searching for \"${query}\"…"
                    style = "body_large"
                    color = "on_surface_variant"
                    padding = 16
                }
            }
            if {
                when = error == "" && !loading && size(results) == 0
                text {
                    value = query == "" ? "No songs yet. Upload one to start." : "No songs match \"${query}\"."
                    style = "body_large"
                    padding = 16
                }
            }
            lazy_column {
                name = "songs"
                weight = 1
                fill_max_width = true
                padding_start = 16
                padding_end = 16
                for {
                    over = range(0, size(results))
                    as = "i"
                    row {
                        key = "${results[i].id}"
                        fill_max_width = true
                        padding_vertical = 8
                        spaced_by = 12
                        on_click {
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/music-songs/log"
                                body = record("log", { song = results[i].id, kind = 15, query = "" })
                                or = ""
                            }
                            navigate {
                                screen = "music/studio"
                                a = results[i].id
                            }
                        }
                        image {
                            url = "${api_url()}/api/music-songs/file/${results[i].song.image}"
                            width = 56
                            height = 56
                            shape = "medium"
                            content_scale = "crop"
                        }
                        column {
                            weight = 1
                            text {
                                value = results[i].song.name
                                style = "title_medium"
                                max_lines = 1
                            }
                            text {
                                value = "${results[i].song.project} · ${results[i].song.genre}${results[i].rating > 0 ? " · rated ${results[i].rating}" : ""}"
                                style = "body_small"
                                color = "on_surface_variant"
                                max_lines = 1
                            }
                            if {
                                when = query != ""
                                text {
                                    value = "Matched by ${matched[results[i].field]}"
                                    style = "label_small"
                                    color = "primary"
                                }
                            }
                            text {
                                value = results[i].snippet
                                highlight = query
                                style = "body_medium"
                                max_lines = 2
                            }
                        }
                        icon_button {
                            icon = results[i].rating > 0 ? "Favorite" : "BookmarkAdd"
                            description = results[i].rating > 0 ? "Unrate ${results[i].song.name}" : "Rate ${results[i].song.name}"
                            on_click {
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/music-songs/rate/${results[i].id}/${results[i].rating > 0 ? 0 : 255}"
                                    body = ""
                                    or = "failed"
                                    error_into = "rating_error"
                                    into = "rated"
                                }
                                if {
                                    when = rated == "failed"
                                    snackbar {
                                        text = rating_error
                                    }
                                    else {
                                        call {
                                            name = "http.post"
                                            url = "${api_url()}/api/music-songs/log"
                                            body = record("log", { song = results[i].id, kind = 18, query = "" })
                                            or = ""
                                        }
                                        set {
                                            name = "results"
                                            value = set_at(results, i, put(obj(results[i]), "rating", results[i].rating > 0 ? 0 : 255))
                                        }
                                    }
                                }
                            }
                        }
                        icon_button {
                            icon = playing == results[i].id && audio_playing() ? "Pause" : "PlayArrow"
                            description = playing == results[i].id && audio_playing() ? "Pause ${results[i].song.name}" : "Play ${results[i].song.name}"
                            on_click {
                                if {
                                    when = playing == results[i].id && audio_playing()
                                    call {
                                        name = "audio.pause"
                                    }
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/music-songs/log"
                                        body = record("log", { song = results[i].id, kind = 14, query = "" })
                                        or = ""
                                    }
                                    else {
                                        call {
                                            name = "audio.play"
                                            url = "${api_url()}/api/music-songs/file/${results[i].id}.mp3${username == "" ? "" : "?key=${url_encode(username)}"}"
                                        }
                                        set {
                                            name = "playing"
                                            value = results[i].id
                                        }
                                        set {
                                            name = "playing_name"
                                            value = results[i].song.name
                                        }
                                        set {
                                            name = "playing_image"
                                            value = results[i].song.image
                                        }
                                        call {
                                            name = "http.post"
                                            url = "${api_url()}/api/music-songs/log"
                                            body = record("log", { song = results[i].id, kind = 13, query = "" })
                                            or = ""
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if {
                    when = more
                    button {
                        key = "more"
                        label = "Show more"
                        spinner = loading && skip > 0
                        enabled = !loading
                        padding_vertical = 8
                        on_click {
                            set {
                                name = "skip"
                                value = size(results)
                            }
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/music-songs/log"
                                body = record("log", { song = 0, kind = 12, query = query })
                                or = ""
                            }
                        }
                    }
                }
            }
            if {
                when = playing != 0
                surface {
                    color = "surface_container_high"
                    fill_max_width = true
                    row {
                        fill_max_width = true
                        padding = 8
                        spaced_by = 8
                        align = "center"
                        box {
                            on_click {
                                navigate {
                                    screen = "music_songs/player"
                                    a = playing
                                }
                            }
                            image {
                                url = "${api_url()}/api/music-songs/file/${playing_image}"
                                width = 48
                                height = 48
                                shape = "small"
                                content_scale = "crop"
                            }
                        }
                        column {
                            weight = 1
                            text {
                                value = playing_name
                                style = "label_large"
                                max_lines = 1
                            }
                            if {
                                when = audio_failed()
                                text {
                                    value = "${playing_name} could not be played. Tap play to try again."
                                    color = "error"
                                    max_lines = 2
                                }
                            }
                            slider {
                                value = audio_position()
                                min = 0
                                max = audio_duration() > 0 ? audio_duration() : 1
                                description = "Scrub ${playing_name}"
                                on_change {
                                    call {
                                        name = "audio.seek"
                                        seconds = it
                                    }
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
                                            name = "audio.seek"
                                            seconds = audio_position()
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
