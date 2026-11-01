id = 46
screen "log_convo" {
    load {
        login {
            database = "log"
        }
    }
    seed = "#455A64"
    arg "a" {
    }
    state "entries" {
        value = []
    }
    state "messages" {
        value = []
    }
    state "warned" {
        value = []
    }
    state "first_shown" {
        value = -1
    }
    state "target" {
        value = -1
    }
    state "name" {
        value = ""
    }
    state "got" {
        value = 0
    }
    state "older" {
        value = true
    }
    state "loaded" {
        value = false
    }
    state "sheet" {
        value = false
    }
    state "picked" {
        value = {}
    }
    state "query" {
        value = ""
    }
    state "chat_shapes" {
        value = ["cookie_9_sided", "circle", "clover_4_leaf", "sunny", "cookie_6_sided", "arch", "soft_burst", "pill"]
    }
    state "tones" {
        value = ["primary_container", "secondary_container", "tertiary_container"]
    }
    state "on_tones" {
        value = ["on_primary_container", "on_secondary_container", "on_tertiary_container"]
    }

    load {
        set {
            name = "entries"
            value = []
        }
        set {
            name = "name"
            value = ""
        }
        set {
            name = "sheet"
            value = false
        }
        set {
            name = "older"
            value = true
        }
        set {
            name = "loaded"
            value = false
        }
        for {
            over = range(0, 2)
            as = "round"
            if {
                when = older
                call {
                    name = "log.read_entry"
                    database = "log"
                    into = "page"
                    log_id = a
                    skip = size(entries)
                    count = 16
                }
                set {
                    name = "got"
                    value = bytes_len(page) / 2630
                }
                for {
                    over = reverse(range(0, got))
                    as = "n"
                    set {
                        name = "entries"
                        value = append(entries, {
                            time = number(trim(bytes_text(page, n * 2630, n * 2630 + 13)))
                            ns = trim(bytes_text(page, n * 2630 + 14, n * 2630 + 23))
                            user = trim(bytes_text(page, n * 2630 + 24, n * 2630 + 44))
                            name = trim(bytes_text(page, n * 2630 + 45, n * 2630 + 77))
                            method = trim(bytes_text(page, n * 2630 + 78, n * 2630 + 85))
                            status = number(trim(bytes_text(page, n * 2630 + 86, n * 2630 + 89)))
                            ms = number(trim(bytes_text(page, n * 2630 + 90, n * 2630 + 96)))
                            ip = trim(bytes_text(page, n * 2630 + 97, n * 2630 + 136))
                            path = trim(bytes_text(page, n * 2630 + 137, n * 2630 + 255))
                            span = trim(bytes_text(page, n * 2630 + 256, n * 2630 + 319))
                            message = trim(bytes_text(page, n * 2630 + 320, n * 2630 + 575))
                            file = trim(bytes_text(page, n * 2630 + 576, n * 2630 + 703))
                            prompt = trim(bytes_text(page, n * 2630 + 704, n * 2630 + 1215))
                            reply = trim(bytes_text(page, n * 2630 + 1216, n * 2630 + 2239))
                            level = trim(bytes_text(page, n * 2630 + 2240, n * 2630 + 2245))
                            event = trim(bytes_text(page, n * 2630 + 2246, n * 2630 + 2501))
                            static_message = trim(bytes_text(page, n * 2630 + 2502, n * 2630 + 2629))
                        })
                    }
                }
                set {
                    name = "older"
                    value = got == 16
                }
            }
        }
        if {
            when = size(entries) > 0
            set {
                name = "name"
                value = entries[0].name
            }
        }
        set {
            name = "loaded"
            value = true
        }
    }

    effect {
        keys = [size(entries), query]
        set {
            name = "messages"
            value = []
        }
        set {
            name = "warned"
            value = []
        }
        for {
            over = reverse(range(0, size(entries)))
            as = "k"
            set {
                name = "e"
                value = entries[k]
            }
            set {
                name = "said_text"
                value = e.message != "" ? e.message : e.file != "" ? e.file : e.prompt != "" ? e.prompt : e.event
            }
            set {
                name = "does"
                value = e.static_message != "" ? capitalize(e.static_message) : "${e.method} ${e.path}"
            }
            set {
                name = "said"
                value = said_text != "" ? "${does} ${said_text}" : does
            }
            if {
                when = query == "" || contains(lower(said), lower(query))
                if {
                    when = size(messages) > 0 && last(messages).text == said && last(messages).level == e.level && e.time - last(messages).time <= 300000
                    set {
                        name = "messages"
                        value = set_at(messages, size(messages) - 1, put(put(last(messages), "time", e.time), "entry", e))
                    }
                    else {
                        set {
                            name = "messages"
                            value = append(messages, {
                                at = k
                                time = e.time
                                text = said
                                level = e.level
                                entry = e
                            })
                        }
                    }
                }
            }
        }
        for {
            over = range(0, size(messages))
            as = "i"
            if {
                when = messages[i].level != "INFO"
                set {
                    name = "warned"
                    value = append(warned, i)
                }
            }
        }
    }

    column {
        fill_max_size = true
        search_bar {
            into = "query"
            placeholder = "Search actions"
            fill_max_width = true
            padding_start = 16
            padding_end = 16
            padding_top = 8
        }
        box {
            weight = 1
            fill_max_width = true
            lazy_column {
                name = "messages"
                fill_max_size = true
                wrap_content_width = "center"
                width_in_max = "expanded"
                fill_max_width = true
                padding_start = 16
                padding_end = 16
                padding_top = 4
                padding_bottom = 16
                if {
                    when = error != ""
                    text {
                        value = error
                        key = "error"
                        color = "error"
                        padding_vertical = 16
                    }
                }
                if {
                    when = loaded && size(messages) == 0
                    text {
                        value = query == "" ? "Nothing yet." : "Nothing matches."
                        key = "nothing"
                        style = "body_medium"
                        color = "on_surface_variant"
                        padding_vertical = 16
                    }
                }
                for {
                    over = range(0, size(messages))
                    as = "i"
                    for {
                        over = [i == 0 || messages[i].time - messages[i - 1].time > 300000]
                        as = "first"
                        for {
                            over = [i == size(messages) - 1 || messages[i + 1].time - messages[i].time > 300000]
                            as = "last"
                            column {
                                key = "${messages[i].at}"
                                animate_item = true
                                fill_max_width = true
                                if {
                                    when = i == 0 || day(messages[i - 1].time) != day(messages[i].time)
                                    box {
                                        fill_max_width = true
                                        padding_top = 12
                                        content_align = "center"
                                        surface {
                                            shape = "circle"
                                            color = "surface_container_high"
                                            text {
                                                value = day(messages[i].time)
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                                padding_horizontal = 12
                                                padding_vertical = 4
                                            }
                                        }
                                    }
                                }
                                box {
                                    fill_max_width = true
                                    padding_top = first ? 14 : 0
                                    box {
                                        match_parent_size = true
                                        column {
                                            width = 40
                                            fill_max_height = true
                                            shape = "corners:${first ? 20 : 0},${first ? 20 : 0},${last ? 20 : 0},${last ? 20 : 0}"
                                            background = "${tones[a % 3]}@0.35"
                                            if {
                                                when = first
                                                box {
                                                    size = 40
                                                    shape = chat_shapes[a % 8]
                                                    background = tones[a % 3]
                                                    content_align = "center"
                                                    text {
                                                        value = initials(name)
                                                        style = "label_large"
                                                        color = on_tones[a % 3]
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    column {
                                        fill_max_width = true
                                        padding_start = 50
                                        align = "start"
                                        if {
                                            when = first
                                            text {
                                                value = name
                                                style = "label_medium"
                                                color = "on_surface_variant"
                                                padding_start = 4
                                                padding_top = 2
                                            }
                                        }
                                        column {
                                            align = "start"
                                            padding_top = 2
                                            on_click {
                                                set {
                                                    name = "picked"
                                                    value = messages[i]
                                                }
                                                set {
                                                    name = "sheet"
                                                    value = true
                                                }
                                            }
                                            surface {
                                                shape = "corners:${first ? 20 : 6},20,20,${last ? 20 : 6}"
                                                color = messages[i].level == "ERROR" ? "error_container" : messages[i].level == "WARN" ? "tertiary_container" : "surface_container_high"
                                                content_color = messages[i].level == "ERROR" ? "on_error_container" : messages[i].level == "WARN" ? "on_tertiary_container" : "on_surface"
                                                width_in_max = 320
                                                column {
                                                    padding_horizontal = 14
                                                    padding_vertical = 10
                                                    spaced_by = 2
                                                    text {
                                                        value = messages[i].level
                                                        style = "label_small"
                                                    }
                                                    text {
                                                        value = messages[i].text
                                                        style = "body_large"
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = last
                                            text {
                                                value = clock(messages[i].time)
                                                style = "label_small"
                                                color = "on_surface_variant"
                                                padding_horizontal = 8
                                                padding_vertical = 4
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            animated_visibility {
                visible = size(warned) > 0
                enter = "scale"
                align = "bottom_end"
                padding = 16
                fab {
                    icon = "ArrowUpward"
                    description = "Previous warning"
                    on_click {
                        set {
                            name = "first_shown"
                            value = -1
                        }
                        for {
                            over = visible_keys("messages")
                            as = "k"
                            for {
                                over = [find(messages, "at", number(k))]
                                as = "i"
                                if {
                                    when = i != -1 && (first_shown == -1 || i < first_shown)
                                    set {
                                        name = "first_shown"
                                        value = i
                                    }
                                }
                            }
                        }
                        set {
                            name = "target"
                            value = -1
                        }
                        for {
                            over = warned
                            as = "r"
                            if {
                                when = r < first_shown
                                set {
                                    name = "target"
                                    value = r
                                }
                            }
                        }
                        if {
                            when = target == -1
                            set {
                                name = "target"
                                value = last(warned)
                            }
                        }
                        scroll_to {
                            list = "messages"
                            index = target + (error != "" ? 1 : 0)
                        }
                    }
                }
            }
            effect {
                keys = [size(messages) == 0 ? 0 : last(messages).at]
                scroll_to {
                    list = "messages"
                    index = size(messages) + 1
                }
            }
            effect {
                keys = [visible_keys("messages")]
                if {
                    when = loaded && older && size(messages) > 0 && first(visible_keys("messages")) == "${messages[0].at}"
                    call {
                        name = "log.read_entry"
                        database = "log"
                        into = "page"
                        log_id = a
                        skip = size(entries)
                        count = 16
                    }
                    set {
                        name = "got"
                        value = bytes_len(page) / 2630
                    }
                    for {
                        over = reverse(range(0, got))
                        as = "n"
                        set {
                            name = "entries"
                            value = append(entries, {
                                time = number(trim(bytes_text(page, n * 2630, n * 2630 + 13)))
                                ns = trim(bytes_text(page, n * 2630 + 14, n * 2630 + 23))
                                user = trim(bytes_text(page, n * 2630 + 24, n * 2630 + 44))
                                name = trim(bytes_text(page, n * 2630 + 45, n * 2630 + 77))
                                method = trim(bytes_text(page, n * 2630 + 78, n * 2630 + 85))
                                status = number(trim(bytes_text(page, n * 2630 + 86, n * 2630 + 89)))
                                ms = number(trim(bytes_text(page, n * 2630 + 90, n * 2630 + 96)))
                                ip = trim(bytes_text(page, n * 2630 + 97, n * 2630 + 136))
                                path = trim(bytes_text(page, n * 2630 + 137, n * 2630 + 255))
                                span = trim(bytes_text(page, n * 2630 + 256, n * 2630 + 319))
                                message = trim(bytes_text(page, n * 2630 + 320, n * 2630 + 575))
                                file = trim(bytes_text(page, n * 2630 + 576, n * 2630 + 703))
                                prompt = trim(bytes_text(page, n * 2630 + 704, n * 2630 + 1215))
                                reply = trim(bytes_text(page, n * 2630 + 1216, n * 2630 + 2239))
                                level = trim(bytes_text(page, n * 2630 + 2240, n * 2630 + 2245))
                                event = trim(bytes_text(page, n * 2630 + 2246, n * 2630 + 2501))
                                static_message = trim(bytes_text(page, n * 2630 + 2502, n * 2630 + 2629))
                            })
                        }
                    }
                    set {
                        name = "older"
                        value = got == 16
                    }
                }
            }
        }
    }
    bottom_sheet {
        visible = sheet
        on_dismiss {
            set {
                name = "sheet"
                value = false
            }
        }
        if {
            when = sheet
            column {
                fill_max_width = true
                padding_horizontal = 24
                padding_bottom = 32
                spaced_by = 12
                text {
                    value = picked.text
                    style = "title_medium"
                }
                for {
                    over = [
                        { label = "Level", value = picked.entry.level },
                        { label = "Event", value = picked.entry.event },
                        { label = "Message", value = picked.entry.message },
                        { label = "File", value = picked.entry.file },
                        { label = "Prompt", value = picked.entry.prompt },
                        { label = "Reply", value = picked.entry.reply },
                        { label = "Endpoint", value = picked.entry.span },
                        { label = "Request", value = "${picked.entry.method} ${picked.entry.path}" },
                        { label = "Time", value = "${day_month(picked.entry.time)} ${clock(picked.entry.time)}:${pad(str(floor(picked.entry.time / 1000) % 60), 2)}" },
                        { label = "Status", value = "${picked.entry.status}" },
                        { label = "Duration", value = "${picked.entry.ms} ms" },
                        { label = "App", value = picked.entry.ns },
                        { label = "Person", value = picked.entry.name },
                        { label = "User id", value = picked.entry.user },
                        { label = "IP", value = picked.entry.ip },
                    ]
                    as = "f"
                    if {
                        when = f.value != ""
                        row {
                            fill_max_width = true
                            spaced_by = 16
                            text {
                                value = f.label
                                style = "label_large"
                                color = "on_surface_variant"
                                width = 88
                            }
                            text {
                                value = f.value
                                style = "body_medium"
                                weight = 1
                            }
                        }
                    }
                }
            }
        }
    }
}
