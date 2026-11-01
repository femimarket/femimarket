screen "log" {
    transition {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 600
    }
    load {
        login {
            database = "log"
        }
    }
    seed = "#455A64"
    state "logs" {
        value = []
    }
    state "people" {
        value = []
    }
    state "acc" {
        value = {}
    }
    state "shown" {
        value = []
    }
    state "sections" {
        value = []
    }
    state "active_total" {
        value = 0
    }
    state "now_ms" {
        value = 0
    }
    state "loaded" {
        value = false
    }
    state "tick" {
        value = 0
    }
    state "derive" {
        value = 0
    }
    state "query" {
        value = ""
    }
    state "active_only" {
        value = false
    }
    state "wide" {
        value = false
    }
    state "log_id" {
        value = 0
    }
    state "show_info" {
        value = true
        local = true
        key = "ui.log.show_info"
    }
    state "show_warn" {
        value = true
        local = true
        key = "ui.log.show_warn"
    }
    state "show_error" {
        value = true
        local = true
        key = "ui.log.show_error"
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

    effect {
        keys = [tick]
        call {
            name = "log.list_log"
            database = "log"
            into = "logs"
        }
        set {
            name = "people"
            value = []
        }
        for {
            over = logs
            as = "row"
            set {
                name = "people"
                value = append(people, obj(row))
            }
        }
        set {
            name = "people"
            value = slice(reverse(sort_by(people, "timestamp")), 0, min(20, size(people)))
        }
        set {
            name = "acc"
            value = {}
        }
        for {
            over = people
            as = "person"
            parallel = true
            call {
                name = "log.read_entry"
                database = "log"
                into = "page"
                log_id = person.id
                skip = 0
                count = 16
            }
            set {
                name = "n"
                value = bytes_len(page) / 2630
            }
            set {
                name = "msgs"
                value = []
            }
            for {
                over = range(0, n)
                as = "i"
                set {
                    name = "said_text"
                    value = trim(bytes_text(page, i * 2630 + 320, i * 2630 + 575)) != "" ? trim(bytes_text(page, i * 2630 + 320, i * 2630 + 575)) : trim(bytes_text(page, i * 2630 + 576, i * 2630 + 703)) != "" ? trim(bytes_text(page, i * 2630 + 576, i * 2630 + 703)) : trim(bytes_text(page, i * 2630 + 704, i * 2630 + 1215)) != "" ? trim(bytes_text(page, i * 2630 + 704, i * 2630 + 1215)) : trim(bytes_text(page, i * 2630 + 2246, i * 2630 + 2501))
                }
                set {
                    name = "does"
                    value = trim(bytes_text(page, i * 2630 + 2502, i * 2630 + 2629)) != "" ? capitalize(trim(bytes_text(page, i * 2630 + 2502, i * 2630 + 2629))) : "${trim(bytes_text(page, i * 2630 + 78, i * 2630 + 85))} ${trim(bytes_text(page, i * 2630 + 137, i * 2630 + 255))}"
                }
                set {
                    name = "msgs"
                    value = append(msgs, {
                        time = number(trim(bytes_text(page, i * 2630, i * 2630 + 13)))
                        text = said_text != "" ? "${does} ${said_text}" : does
                        level = trim(bytes_text(page, i * 2630 + 2240, i * 2630 + 2245))
                    })
                }
            }
            if {
                when = n > 0
                set {
                    name = "acc"
                    value = put(acc, str(person.id), {
                        id = person.id
                        name = trim(bytes_text(page, (n - 1) * 2630 + 45, (n - 1) * 2630 + 77))
                        ns = trim(bytes_text(page, (n - 1) * 2630 + 14, (n - 1) * 2630 + 23))
                        last_time = last(msgs).time
                        msgs = msgs
                    })
                }
            }
        }
        set {
            name = "now_ms"
            value = now()
        }
        set {
            name = "loaded"
            value = true
        }
        set {
            name = "derive"
            value = derive + 1
        }
        wait {
            millis = 5000
        }
        set {
            name = "tick"
            value = tick + 1
        }
    }
    effect {
        keys = [derive, query, active_only, show_info, show_warn, show_error]
        set {
            name = "shown"
            value = []
        }
        for {
            over = people
            as = "person"
            if {
                when = has(acc, str(person.id))
                for {
                    over = [get(acc, str(person.id))]
                    as = "c"
                    set {
                        name = "last"
                        value = ""
                    }
                    set {
                        name = "level"
                        value = ""
                    }
                    for {
                        over = c.msgs
                        as = "m"
                        if {
                            when = m.level == "INFO" ? show_info : m.level == "WARN" ? show_warn : show_error
                            set {
                                name = "last"
                                value = m.text
                            }
                            set {
                                name = "level"
                                value = m.level
                            }
                        }
                    }
                    if {
                        when = last != "" && (query == "" || contains(lower(c.name), lower(query))) && (!active_only || now_ms - c.last_time < 60000)
                        set {
                            name = "shown"
                            value = append(shown, { id = c.id, name = c.name != "" ? c.name : "Person ${c.id}", ns = c.ns, last_time = c.last_time, last = last, level = level, active = now_ms - c.last_time < 60000, today = is_today(c.last_time) })
                        }
                    }
                }
            }
        }
        set {
            name = "shown"
            value = reverse(sort_by(shown, "last_time"))
        }
        set {
            name = "today_rows"
            value = []
        }
        set {
            name = "earlier_rows"
            value = []
        }
        for {
            over = shown
            as = "s"
            if {
                when = s.today
                set {
                    name = "today_rows"
                    value = append(today_rows, s)
                }
                else {
                    set {
                        name = "earlier_rows"
                        value = append(earlier_rows, s)
                    }
                }
            }
        }
        set {
            name = "sections"
            value = [{ name = "Today", rows = today_rows }, { name = "Earlier", rows = earlier_rows }]
        }
        set {
            name = "active_total"
            value = 0
        }
        for {
            over = shown
            as = "s"
            if {
                when = s.active
                set {
                    name = "active_total"
                    value = active_total + 1
                }
            }
        }
    }

    scaffold {
        top_app_bar {
            title = "Logs"
            subtitle = loaded ? "${size(shown)} people · ${active_total} active now" : ""
            back = back_count() > 1
            tone = "primary_container"
        }
        list_detail {
            into = "wide"
            list {
                column {
                    fill_max_size = true
                    wrap_content_width = "center"
                    width_in_max = "expanded"
                    fill_max_width = true
                    search_bar {
                        into = "query"
                        placeholder = "Search people"
                        fill_max_width = true
                        padding_start = 16
                        padding_end = 16
                        padding_top = 16
                    }
                    row {
                        scroll = "horizontal"
                        padding_start = 16
                        padding_end = 16
                        padding_top = 12
                        padding_bottom = 8
                        spaced_by = 8
                        filter_chip {
                            selected = !active_only
                            label = "All"
                            on_click {
                                set {
                                    name = "active_only"
                                    value = false
                                }
                            }
                        }
                        filter_chip {
                            selected = active_only
                            label = "Active now"
                            on_click {
                                set {
                                    name = "active_only"
                                    value = true
                                }
                            }
                        }
                        filter_chip {
                            selected = show_info
                            label = "Info"
                            on_click {
                                set {
                                    name = "show_info"
                                    value = !show_info
                                }
                            }
                        }
                        filter_chip {
                            selected = show_warn
                            label = "Warn"
                            on_click {
                                set {
                                    name = "show_warn"
                                    value = !show_warn
                                }
                            }
                        }
                        filter_chip {
                            selected = show_error
                            label = "Error"
                            on_click {
                                set {
                                    name = "show_error"
                                    value = !show_error
                                }
                            }
                        }
                    }
                    lazy_column {
                        weight = 1
                        fill_max_width = true
                        padding_start = 16
                        padding_end = 16
                        padding_bottom = 96
                        spaced_by = 2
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
                            when = !loaded
                            for {
                                over = range(0, 4)
                                as = "p"
                                list_item {
                                    key = "placeholder${p}"
                                    color = "surface_container_low"
                                    margin_top = p == 0 ? 16 : 0
                                    shape = "corners:${p == 0 ? 24 : 4},${p == 0 ? 24 : 4},${p == 3 ? 24 : 4},${p == 3 ? 24 : 4}"
                                    headline {
                                        box {
                                            width = 140
                                            height = 14
                                            shimmer = true
                                            shape = "circle"
                                            background = "surface_container_highest"
                                        }
                                    }
                                    supporting {
                                        box {
                                            margin_top = 8
                                            width = 220
                                            height = 12
                                            shimmer = true
                                            shape = "circle"
                                            background = "surface_container_highest"
                                        }
                                    }
                                    leading {
                                        box {
                                            size = 48
                                            shimmer = true
                                            shape = "circle"
                                            background = "surface_container_highest"
                                        }
                                    }
                                }
                            }
                        }
                        if {
                            when = loaded && size(shown) == 0
                            column {
                                key = "empty"
                                fill_max_width = true
                                padding_vertical = 48
                                align = "center"
                                spaced_by = 12
                                icon {
                                    name = "SearchOff"
                                    size = 48
                                    tint = "on_surface_variant"
                                }
                                if {
                                    when = query == "" && !active_only && show_info && show_warn && show_error
                                    text {
                                        value = "No saved requests yet"
                                        style = "title_medium"
                                    }
                                    else {
                                        text {
                                            value = "Nobody matches"
                                            style = "title_medium"
                                        }
                                        text {
                                            value = "Try a name, or turn a level back on."
                                            style = "body_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                            }
                        }
                        if {
                            when = loaded
                            for {
                                over = sections
                                as = "section"
                                if {
                                    when = size(section.rows) > 0
                                    text {
                                        value = section.name
                                        key = section.name
                                        style = "label_large"
                                        color = "primary"
                                        animate_item = true
                                        padding_start = 8
                                        padding_top = 20
                                        padding_bottom = 8
                                    }
                                    for {
                                        over = range(0, size(section.rows))
                                        as = "position"
                                        for {
                                            over = [section.rows[position]]
                                            as = "person"
                                            list_item {
                                                key = "person${person.id}"
                                                animate_item = true
                                                shape = "corners:${position == 0 ? 24 : 4},${position == 0 ? 24 : 4},${position == size(section.rows) - 1 ? 24 : 4},${position == size(section.rows) - 1 ? 24 : 4}"
                                                color = wide && log_id == person.id ? "secondary_container" : "surface_container_low"
                                                fill_max_width = true
                                                headline {
                                                    text {
                                                        value = person.name
                                                        max_lines = 1
                                                    }
                                                }
                                                supporting {
                                                    text {
                                                        value = person.last
                                                        max_lines = 1
                                                        color = person.active ? "on_surface" : "on_surface_variant"
                                                    }
                                                }
                                                leading {
                                                    box {
                                                        size = 48
                                                        box {
                                                            size = 48
                                                            shape = chat_shapes[(person.id) % 8]
                                                            background = tones[(person.id) % 3]
                                                            content_align = "center"
                                                            text {
                                                                value = initials(person.name)
                                                                style = "title_medium"
                                                                color = on_tones[(person.id) % 3]
                                                            }
                                                        }
                                                        box {
                                                            size = 12
                                                            shape = "circle"
                                                            background = person.active ? "#2E7D32" : "transparent"
                                                            align = "bottom_end"
                                                        }
                                                    }
                                                }
                                                trailing {
                                                    column {
                                                        align = "end"
                                                        spaced_by = 6
                                                        text {
                                                            value = is_today(person.last_time) ? clock(person.last_time) : day(person.last_time)
                                                            style = "label_medium"
                                                            color = person.active ? "primary" : "on_surface_variant"
                                                        }
                                                        text {
                                                            value = person.level
                                                            style = "label_small"
                                                            color = person.level == "ERROR" ? "error" : person.level == "WARN" ? "tertiary" : "on_surface_variant"
                                                        }
                                                    }
                                                }
                                                on_click {
                                                    set {
                                                        name = "log_id"
                                                        value = person.id
                                                    }
                                                    if {
                                                        when = !wide
                                                        navigate {
                                                            screen = "log/person"
                                                            a = person.id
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
            detail {
                if {
                    when = log_id == 0
                    column {
                        fill_max_size = true
                        align = "center"
                        arrangement = "center"
                        spaced_by = 12
                        icon {
                            name = "Forum"
                            size = 64
                            tint = "primary"
                        }
                        text {
                            value = "Pick a person"
                            style = "title_large"
                        }
                        text {
                            value = "What they did opens here."
                            style = "body_medium"
                            color = "on_surface_variant"
                        }
                    }
                    else {
                        embed {
                            screen = "log-convo"
                            a = log_id
                        }
                    }
                }
            }
        }
    }
}
