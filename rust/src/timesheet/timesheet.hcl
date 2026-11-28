// Today: one entry for the day shown, a stack of lines. A line is one of the eight components with the name the person
// gave it, each component drawn once below: time_span, length, number, items, name, photos, checklist and text. Every
// change is saved on this phone at once and sent to the server behind it; with no connection it waits and tries again.
// A handed-in entry is locked.
screen "timesheet" {
    seed = "#5B4BDB"
    // How things move: press is the spring a tapped element squashes and bounces back with, fade how the glow
    // changes colour, roll how a changed digit rolls into place.
    state "press" {
        value = { spring = { damping = 0.5, stiffness = 1500 } }
    }
    state "fade" {
        value = { millis = 900 }
    }
    state "roll" {
        value = { millis = 300 }
    }
    // The template picked on the template screen and its lines, { component, name, unit, subtracts } each, kept on
    // this phone only; empty until one is picked.
    state "template" {
        value = ""
        local = true
        key = "timesheet.template"
    }
    state "template_lines" {
        value = []
        local = true
        key = "timesheet.template_lines"
    }
    // Every entry on this phone, each saved on its own under made, the phone's clock when it was made:
    // { made, day, lines, gone, handed_in, sent, touched }. A line is { component, name, unit, subtracts } plus
    // { made, start, end, minutes, number, text, items, gone_items, kept }; an item is { made, name, amount, done,
    // photo, original_name }: photo is the new file name the server saved it under, original_name the name it had on
    // the phone. gone holds lines taken off, gone_items items taken off, until the server has them. sent is false while
    // a change waits to go; touched is false until the person changes the entry.
    state "entries" {
        value = []
        local = true
        key = "timesheet.entries"
        each = "made"
    }
    // Given by the summary when it opens Today: the day, the entry picked (its made), or pick_new = 1 for a new entry.
    state "pick_day" {
        value = ""
    }
    state "pick_made" {
        value = ""
    }
    state "pick_new" {
        value = ""
    }
    // The entry shown, by its made; 0 shows the day's open entry, or a new one when the day has none.
    state "shown_made" {
        value = 0
    }
    // The day shown and today, days since 1970; at is the shown entry's place in entries.
    state "today_day" {
        value = 0
    }
    state "day" {
        value = 0
    }
    state "at" {
        value = -1
    }
    // The eight components, in the order of the Line COMPONENT_ consts, each with the colour the page glows in while
    // one of its lines is in focus.
    state "components" {
        value = [
            { component = "time_span", title = "Time span", about = "A start and an end", icon = "Schedule", glow = "primary" },
            { component = "length", title = "Length of time", about = "Hours and minutes", icon = "Timelapse", glow = "tertiary" },
            { component = "number", title = "Number", about = "One number, with a unit if it has one", icon = "Summarize", glow = "secondary" },
            { component = "items", title = "Items with amounts", about = "Things and how many of each", icon = "Category", glow = "secondary" },
            { component = "name", title = "Name", about = "One name, offered again next time", icon = "Person", glow = "primary" },
            { component = "photos", title = "Photos", about = "Pictures from the camera or the phone", icon = "PhotoCamera", glow = "tertiary" },
            { component = "checklist", title = "Checklist", about = "Things to tick off", icon = "Check", glow = "secondary" },
            { component = "text", title = "Text", about = "Anything to write", icon = "Description", glow = "tertiary" },
        ]
    }
    state "weekdays" {
        value = ["MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY"]
    }
    // Worked minutes, how many Time span lines, whether every one has a start and an end, and whether the shown
    // entry is handed in: worked out again on every change.
    state "worked" {
        value = 0
    }
    state "spans" {
        value = 0
    }
    // The worked time in words, under the title.
    state "worked_text" {
        value = ""
    }
    state "spans_done" {
        value = false
    }
    state "locked" {
        value = false
    }
    // The colour the page glows in: the focused line's component's, else primary.
    state "glow" {
        value = "primary"
    }
    // True from Hand in the day until the server has the handed-in entry; then the summary opens.
    state "handing_in" {
        value = false
    }
    state "adding" {
        value = false
    }
    // The sheet that names a new line: its component, then the name, unit and take-off the person gives it.
    state "naming" {
        value = ""
    }
    state "line_name" {
        value = ""
    }
    state "line_unit" {
        value = ""
    }
    state "line_subtracts" {
        value = false
    }
    // Lines of the chosen piece the person named before, this entry's taken-off ones first: { name, unit, subtracts }.
    state "line_suggestions" {
        value = []
    }
    // The time picker: the line's place and which value it sets, start, end or minutes.
    state "picking_line" {
        value = -1
    }
    state "picking_field" {
        value = ""
    }
    state "picked" {
        value = 480
    }
    // The sheet: the line's place, the item's made, what is being written, and the text so far.
    state "editing_line" {
        value = -1
    }
    state "editing_item" {
        value = 0
    }
    state "editing" {
        value = ""
    }
    state "draft" {
        value = ""
    }
    state "draft_amount" {
        value = ""
    }
    state "suggestions" {
        value = []
    }
    state "picked_file" {
        value = null
    }
    // The picked photo's own file name, as it was on the phone.
    state "picked_name" {
        value = ""
    }
    state "photo_name" {
        value = ""
    }
    // Working values of the steps below.
    state "recent" {
        value = []
    }
    state "carried" {
        value = []
    }
    state "made_lines" {
        value = []
    }
    state "got_items" {
        value = []
    }
    state "entry_id" {
        value = ""
    }
    state "line_id" {
        value = ""
    }
    state "pulled_entries" {
        value = []
    }
    state "pulled_lines" {
        value = []
    }
    state "pulled_items" {
        value = []
    }
    state "place" {
        value = -1
    }
    // True once a send got no answer, until a send goes through; attempt counts the tries again.
    state "failed" {
        value = false
    }
    state "attempt" {
        value = 0
    }

    // Entry rows (192 bytes), as blob/entry.rs lays them out.
    record "entry" {
        size = 192
        id = number(64, 8)
        made = number(72, 8)
        handed_in = number(80, 8)
        day = number(96, 4)
    }
    // Line rows (512 bytes), as blob/line.rs lays them out. A start or end of 65535 is -1: not set.
    record "line" {
        size = 512
        entry = number(64, 8)
        id = number(72, 8)
        made = number(80, 8)
        number = number(96, 8)
        minutes = number(104, 4)
        start = number(108, 2)
        end = number(110, 2)
        position = number(112, 2)
        component = number(114, 1)
        removed = number(115, 1)
        subtracts = number(116, 1)
        name = text(152, 64)
        text = text(216, 256)
        unit = text(472, 32)
    }
    // Item rows (320 bytes), as blob/item.rs lays them out.
    record "item" {
        size = 320
        line = number(64, 8)
        id = number(72, 8)
        made = number(80, 8)
        amount = number(96, 8)
        done = number(104, 1)
        removed = number(105, 1)
        name = text(144, 64)
        photo = text(208, 32)
        original_name = text(240, 64)
    }

    load {
        set {
            name = "today_day"
            value = floor(today() / 86400000)
        }
        set {
            name = "day"
            value = pick_day != "" ? number(pick_day) : floor(today() / 86400000)
        }
        set {
            name = "shown_made"
            value = pick_made != "" ? number(pick_made) : 0
        }
    }

    // No template picked yet: the template screen first.
    effect {
        keys = [template]
        if {
            when = template == ""
            navigate {
                screen = "timesheet/template"
                replace = true
            }
        }
    }

    // The entry shown: the one picked, else the day's open entry. A day with none, or a new entry asked for, gets a
    // new one: the template's lines, then every line that was in each of the last 3 entries the person changed.
    effect {
        keys = [day, size(entries), template, shown_made, pick_new]
        set {
            name = "at"
            value = shown_made != 0 ? find(entries, "made", shown_made) : -1
        }
        if {
            when = shown_made == 0 && pick_new != "1"
            for {
                over = range(0, size(entries))
                as = "i"
                if {
                    when = at < 0 && entries[i].day == day && entries[i].handed_in == 0
                    set {
                        name = "at"
                        value = i
                    }
                }
            }
        }
        if {
            when = at < 0 && template != ""
            set {
                name = "recent"
                value = []
            }
            for {
                over = reverse(sort_by(entries, "day"))
                as = "e"
                if {
                    when = e.touched && size(recent) < 3
                    set {
                        name = "recent"
                        value = append(recent, e)
                    }
                }
            }
            set {
                name = "carried"
                value = []
            }
            if {
                when = size(recent) == 3
                for {
                    over = recent[0].lines
                    as = "d"
                    if {
                        when = find(template_lines, "name", d.name) < 0 && find(recent[1].lines, "name", d.name) >= 0 && find(recent[2].lines, "name", d.name) >= 0
                        set {
                            name = "carried"
                            value = append(carried, pick(d, ["component", "name", "unit", "subtracts"]))
                        }
                    }
                }
            }
            set {
                name = "made_lines"
                value = []
            }
            for {
                over = template_lines
                as = "n"
                set {
                    name = "made_lines"
                    value = append(made_lines, merge(n, { made = now() + size(made_lines), start = -1, end = -1, minutes = 0, number = "", text = "", items = [], gone_items = [], kept = false }))
                }
            }
            for {
                over = carried
                as = "n"
                set {
                    name = "made_lines"
                    value = append(made_lines, merge(n, { made = now() + size(made_lines), start = -1, end = -1, minutes = 0, number = "", text = "", items = [], gone_items = [], kept = true }))
                }
            }
            set {
                name = "shown_made"
                value = now()
            }
            set {
                name = "pick_new"
                value = ""
            }
            set {
                name = "entries"
                value = append(entries, { made = shown_made, day = day, lines = made_lines, gone = [], handed_in = 0, sent = true, touched = false })
            }
            set {
                name = "at"
                value = size(entries) - 1
            }
        }
    }

    // The worked time: every Time span from start to end (an end before the start is the next morning), less every
    // length that is taken off.
    effect {
        keys = [entries, at]
        if {
            when = at >= 0 && at < size(entries)
            set {
                name = "worked"
                value = 0
            }
            set {
                name = "spans"
                value = 0
            }
            set {
                name = "spans_done"
                value = true
            }
            for {
                over = entries[at].lines
                as = "l"
                if {
                    when = l.component == "time_span"
                    set {
                        name = "spans"
                        value = spans + 1
                    }
                    if {
                        when = l.start >= 0 && l.end >= 0
                        set {
                            name = "worked"
                            value = worked + (l.end - l.start + 1440) % 1440
                        }
                        else {
                            set {
                                name = "spans_done"
                                value = false
                            }
                        }
                    }
                }
                if {
                    when = l.subtracts
                    set {
                        name = "worked"
                        value = worked - l.minutes
                    }
                }
            }
            set {
                name = "locked"
                value = entries[at].handed_in > 0
            }
            set {
                name = "worked_text"
                value = spans > 0 && spans_done ? "${floor(max(worked, 0) / 60)}h ${pad("${max(worked, 0) % 60}", 2)}m worked" : "No hours yet. Tap a time to set it."
            }
        }
    }

    // This person's last 30 days from the server, for entries this phone doesn't have, as on a new phone. An entry
    // this phone already has stays as it is here. With no connection this waits for the next open.
    effect {
        keys = [template != ""]
        if {
            when = template != ""
            call {
                name = "http.bytes"
                url = "${api_url()}/api/timesheet/entries"
                from = floor(today() / 86400000) - 30
                as = "entry"
                into = "pulled_entries"
                or = []
            }
            call {
                name = "http.bytes"
                url = "${api_url()}/api/timesheet/lines"
                from = floor(today() / 86400000) - 30
                as = "line"
                into = "pulled_lines"
                or = []
            }
            call {
                name = "http.bytes"
                url = "${api_url()}/api/timesheet/items"
                from = floor(today() / 86400000) - 30
                as = "item"
                into = "pulled_items"
                or = []
            }
            for {
                over = range(0, size(pulled_entries))
                as = "r"
                if {
                    when = find(entries, "made", pulled_entries[r].made) < 0
                    set {
                        name = "made_lines"
                        value = []
                    }
                    for {
                        over = range(0, size(pulled_lines))
                        as = "x"
                        if {
                            when = pulled_lines[x].entry == pulled_entries[r].id && pulled_lines[x].removed == 0
                            set {
                                name = "got_items"
                                value = []
                            }
                            for {
                                over = range(0, size(pulled_items))
                                as = "y"
                                if {
                                    when = pulled_items[y].line == pulled_lines[x].id && pulled_items[y].removed == 0
                                    set {
                                        name = "got_items"
                                        value = append(got_items, { made = pulled_items[y].made, name = pulled_items[y].name, amount = pulled_items[y].amount / 1000, done = pulled_items[y].done == 1, photo = pulled_items[y].photo, original_name = pulled_items[y].original_name })
                                    }
                                }
                            }
                            set {
                                name = "made_lines"
                                value = append(made_lines, { name = pulled_lines[x].name, component = components[pulled_lines[x].component - 1].component, unit = pulled_lines[x].unit, subtracts = pulled_lines[x].subtracts == 1, made = pulled_lines[x].made, start = pulled_lines[x].start > 1440 ? -1 : pulled_lines[x].start, end = pulled_lines[x].end > 1440 ? -1 : pulled_lines[x].end, minutes = pulled_lines[x].minutes, number = pulled_lines[x].number == 0 ? "" : "${pulled_lines[x].number / 1000}", text = pulled_lines[x].text, items = got_items, gone_items = [], kept = false })
                            }
                        }
                    }
                    set {
                        name = "place"
                        value = find(entries, "day", pulled_entries[r].day)
                    }
                    if {
                        when = place >= 0 && !entries[place].touched
                        set {
                            name = "entries"
                            value = set_at(entries, place, { made = pulled_entries[r].made, day = pulled_entries[r].day, lines = made_lines, gone = [], handed_in = pulled_entries[r].handed_in, sent = true, touched = true })
                        }
                        else {
                            set {
                                name = "entries"
                                value = append(entries, { made = pulled_entries[r].made, day = pulled_entries[r].day, lines = made_lines, gone = [], handed_in = pulled_entries[r].handed_in, sent = true, touched = true })
                            }
                        }
                    }
                }
            }
        }
    }

    // Sends every changed entry a moment after the last change: the entry, each of its lines with their items, and
    // the lines and items taken off; a handed-in entry last of all, so its lines go before it locks. A send with no
    // answer leaves the entry waiting; a refused one (it was handed in elsewhere) stops waiting and says why.
    effect {
        keys = [entries, attempt]
        wait {
            millis = 800
        }
        set {
            name = "failed"
            value = false
        }
        for {
            over = range(0, size(entries))
            as = "i"
            if {
                when = !entries[i].sent
                set {
                    name = "failed"
                    value = true
                }
                call {
                    name = "http.post"
                    url = "${api_url()}/api/timesheet/entry"
                    body = record("entry", { made = entries[i].made, handed_in = 0, day = entries[i].day })
                    or = "0"
                    into = "entry_id"
                }
                if {
                    when = entry_id == "0"
                    snackbar {
                        text = error_status == 409 ? "This entry was already handed in, so the last change wasn't kept." : "The server didn't take this entry. It stays on this phone."
                    }
                    else {
                        for {
                            over = range(0, size(entries[i].lines))
                            as = "j"
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/timesheet/line"
                                body = record("line", { entry = number(entry_id), made = entries[i].lines[j].made, position = j, component = find(components, "component", entries[i].lines[j].component) + 1, removed = 0, subtracts = entries[i].lines[j].subtracts ? 1 : 0, unit = entries[i].lines[j].unit, name = entries[i].lines[j].name, text = entries[i].lines[j].text, number = entries[i].lines[j].number == "" ? 0 : round(number(entries[i].lines[j].number) * 1000), minutes = entries[i].lines[j].minutes, start = entries[i].lines[j].start, end = entries[i].lines[j].end })
                                into = "line_id"
                            }
                            for {
                                over = entries[i].lines[j].items
                                as = "thing"
                                // A photo still on the phone goes up first, and the item keeps the server's name for it.
                                if {
                                    when = thing.photo == "" && has(thing, "data") && thing.data != ""
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/timesheet/photo"
                                        body = from_base64(thing.data)
                                        into = "photo_name"
                                    }
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/timesheet/item"
                                        body = record("item", { line = number(line_id), made = thing.made, amount = 0, done = 0, removed = 0, name = thing.name, original_name = has(thing, "original_name") ? thing.original_name : "", photo = photo_name })
                                    }
                                    set {
                                        name = "entries"
                                        value = set_at(entries, i, merge(entries[i], { lines = set_at(entries[i].lines, j, merge(entries[i].lines[j], { items = set_at(entries[i].lines[j].items, find(entries[i].lines[j].items, "made", thing.made), merge(thing, { photo = photo_name, data = "" })) })) }))
                                    }
                                }
                                if {
                                    when = !(thing.photo == "" && has(thing, "data") && thing.data != "")
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/timesheet/item"
                                        body = record("item", { line = number(line_id), made = thing.made, amount = round(thing.amount * 1000), done = thing.done ? 1 : 0, removed = 0, name = thing.name, original_name = has(thing, "original_name") ? thing.original_name : "", photo = thing.photo })
                                    }
                                }
                            }
                            for {
                                over = entries[i].lines[j].gone_items
                                as = "thing"
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/timesheet/item"
                                    body = record("item", { line = number(line_id), made = thing.made, amount = round(thing.amount * 1000), done = thing.done ? 1 : 0, removed = 1, name = thing.name, original_name = has(thing, "original_name") ? thing.original_name : "", photo = thing.photo })
                                }
                            }
                        }
                        for {
                            over = entries[i].gone
                            as = "g"
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/timesheet/line"
                                body = record("line", { entry = number(entry_id), made = g.made, position = 0, component = find(components, "component", g.component) + 1, removed = 1, subtracts = g.subtracts ? 1 : 0, unit = g.unit, name = g.name, text = g.text, start = -1, end = -1 })
                            }
                        }
                        if {
                            when = entries[i].handed_in > 0
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/timesheet/entry"
                                body = record("entry", { made = entries[i].made, handed_in = entries[i].handed_in, day = entries[i].day })
                            }
                        }
                    }
                }
                set {
                    name = "entries"
                    value = set_at(entries, i, merge(entries[i], { sent = true }))
                }
            }
        }
        set {
            name = "failed"
            value = false
        }
    }

    // The page glows in the colour of the line in focus: the one being timed, written or named.
    effect {
        keys = [picking_field, picking_line, editing, editing_line, naming, at]
        set {
            name = "glow"
            value = at >= 0 && at < size(entries) && picking_field != "" && picking_line >= 0 && picking_line < size(entries[at].lines) ? components[find(components, "component", entries[at].lines[picking_line].component)].glow : at >= 0 && at < size(entries) && editing != "" && editing_line >= 0 && editing_line < size(entries[at].lines) ? components[find(components, "component", entries[at].lines[editing_line].component)].glow : naming != "" ? components[find(components, "component", naming)].glow : "primary"
        }
    }

    // Once the server has the handed-in entry, the summary opens on its day.
    effect {
        keys = [entries, handing_in]
        if {
            when = handing_in && at >= 0 && at < size(entries) && entries[at].handed_in > 0 && entries[at].sent
            set {
                name = "handing_in"
                value = false
            }
            navigate {
                screen = "timesheet/summary"
                b = "pick_day=${day}"
            }
        }
    }

    // After a send with no answer, try again every 15 seconds.
    effect {
        keys = [failed]
        if {
            when = failed
            wait {
                millis = 15000
            }
            set {
                name = "attempt"
                value = attempt + 1
            }
        }
    }

    box {
        fill_max_size = true
        background = "surface"
        box {
            fill_max_size = true
            gradient = ["${glow}@0.55", "tertiary@0.35", "surface@0"]
            animate = fade
            blur = 90
        }
        if {
            when = template != "" && at >= 0 && at < size(entries)
            scaffold {
                color = "transparent"
                floating_action_button {
                    if {
                        when = !locked
                        extended_fab {
                            label = "Add a line"
                            icon = "Add"
                            scale = pressed ? 0.92 : 1
                            animate = press
                            on_click {
                                set {
                                    name = "adding"
                                    value = true
                                }
                            }
                        }
                    }
                }
                surface {
                    fill_max_size = true
                    color = "transparent"
                    content_color = "on_surface"
                    lazy_column {
                        name = "lines"
                        fill_max_size = true
                        padding_start = 24
                        padding_end = 24
                        padding_top = 40
                        padding_bottom = 120
                        spaced_by = 32
                        column {
                            key = "head"
                            spaced_by = 4
                            row {
                                fill_max_width = true
                                align = "center"
                                text {
                                    weight = 1
                                    value = locked ? "${weekdays[weekday(day * 86400000) - 1]} ${upper(day_month(day * 86400000))} · HANDED IN ${clock(entries[at].handed_in)} · LOCKED" : "${weekdays[weekday(day * 86400000) - 1]} ${upper(day_month(day * 86400000))}"
                                    style = "label_small"
                                    color = "on_surface_variant"
                                }
                                icon_button {
                                    icon = "DateRange"
                                    description = "The week"
                                    scale = pressed ? 0.92 : 1
                                    animate = press
                                    on_click {
                                        navigate {
                                            screen = "timesheet/summary"
                                            b = "pick_day=${day}"
                                        }
                                    }
                                }
                                icon_button {
                                    icon = "ArrowBack"
                                    description = "The day before"
                                    scale = pressed ? 0.92 : 1
                                    animate = press
                                    on_click {
                                        set {
                                            name = "day"
                                            value = day - 1
                                        }
                                        set {
                                            name = "shown_made"
                                            value = 0
                                        }
                                    }
                                }
                                icon_button {
                                    icon = "ArrowForward"
                                    description = "The day after"
                                    enabled = day < today_day
                                    scale = pressed ? 0.92 : 1
                                    animate = press
                                    on_click {
                                        set {
                                            name = "day"
                                            value = day + 1
                                        }
                                        set {
                                            name = "shown_made"
                                            value = 0
                                        }
                                    }
                                }
                            }
                            text {
                                value = day == today_day ? "Today" : day == today_day - 1 ? "Yesterday" : capitalize(lower(weekdays[weekday(day * 86400000) - 1]))
                                style = "display_large"
                            }
                            row {
                                for {
                                    over = range(0, len(worked_text))
                                    as = "p"
                                    animated_content {
                                        key = substr(worked_text, p, p + 1)
                                        as = "shown"
                                        enter = ["slide_up", "fade"]
                                        exit = ["slide_up", "fade"]
                                        animate = roll
                                        text {
                                            value = shown
                                            style = "body_medium"
                                            color = "on_surface_variant"
                                        }
                                    }
                                }
                            }
                            if {
                                when = failed && count_where(entries, "sent", false) > 0
                                text {
                                    value = "SAVED ON THIS PHONE · SENDS WHEN BACK ONLINE"
                                    style = "label_small"
                                    color = "tertiary"
                                    padding_top = 8
                                }
                            }
                        }
                        for {
                            over = entries[at].lines
                            as = "l"
                            column {
                                key = l.made
                                animate_item = true
                                spaced_by = 10
                                row {
                                    fill_max_width = true
                                    align = "center"
                                    spaced_by = 12
                                    icon {
                                        name = components[find(components, "component", l.component)].icon
                                        tint = "primary"
                                    }
                                    text {
                                        weight = 1
                                        value = l.name
                                        style = "title_medium"
                                    }
                                    if {
                                        when = !locked && !(l.component == "time_span" && count_where(entries[at].lines, "component", "time_span") == 1)
                                        icon_button {
                                            icon = "Close"
                                            description = "Take this line off"
                                            scale = pressed ? 0.92 : 1
                                            animate = press
                                            on_click {
                                                set {
                                                    name = "entries"
                                                    value = set_at(entries, at, merge(entries[at], { lines = remove_at(entries[at].lines, find(entries[at].lines, "made", l.made)), gone = append(entries[at].gone, l), sent = false, touched = true }))
                                                }
                                            }
                                        }
                                    }
                                }
                                if {
                                    when = l.kept
                                    text {
                                        value = "KEPT FROM YOUR LAST 3 DAYS"
                                        style = "label_small"
                                        color = "primary"
                                    }
                                }

                                // time_span: a start and an end, each from the native time picker, or the live clock.
                                if {
                                    when = l.component == "time_span"
                                    column {
                                        spaced_by = 12
                                        row {
                                            spaced_by = 32
                                            column {
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    if {
                                                        when = !locked
                                                        set {
                                                            name = "picking_line"
                                                            value = find(entries[at].lines, "made", l.made)
                                                        }
                                                        set {
                                                            name = "picked"
                                                            value = l.start >= 0 ? l.start : 480
                                                        }
                                                        set {
                                                            name = "picking_field"
                                                            value = "start"
                                                        }
                                                    }
                                                }
                                                text {
                                                    value = "START"
                                                    style = "label_small"
                                                    color = "on_surface_variant"
                                                }
                                                row {
                                                    for {
                                                        over = range(0, len(l.start >= 0 ? clock_minutes(l.start) : "--:--"))
                                                        as = "p"
                                                        animated_content {
                                                            key = substr(l.start >= 0 ? clock_minutes(l.start) : "--:--", p, p + 1)
                                                            as = "shown"
                                                            enter = ["slide_up", "fade"]
                                                            exit = ["slide_up", "fade"]
                                                            animate = roll
                                                            text {
                                                                value = shown
                                                                style = "display_small"
                                                                color = l.start >= 0 ? "on_surface" : "on_surface_variant"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            column {
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    if {
                                                        when = !locked
                                                        set {
                                                            name = "picking_line"
                                                            value = find(entries[at].lines, "made", l.made)
                                                        }
                                                        set {
                                                            name = "picked"
                                                            value = l.end >= 0 ? l.end : 960
                                                        }
                                                        set {
                                                            name = "picking_field"
                                                            value = "end"
                                                        }
                                                    }
                                                }
                                                text {
                                                    value = "END"
                                                    style = "label_small"
                                                    color = "on_surface_variant"
                                                }
                                                row {
                                                    for {
                                                        over = range(0, len(l.end >= 0 ? clock_minutes(l.end) : "--:--"))
                                                        as = "p"
                                                        animated_content {
                                                            key = substr(l.end >= 0 ? clock_minutes(l.end) : "--:--", p, p + 1)
                                                            as = "shown"
                                                            enter = ["slide_up", "fade"]
                                                            exit = ["slide_up", "fade"]
                                                            animate = roll
                                                            text {
                                                                value = shown
                                                                style = "display_small"
                                                                color = l.end >= 0 ? "on_surface" : "on_surface_variant"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = l.start >= 0 && l.end >= 0 && l.end < l.start
                                            text {
                                                value = "ENDS THE NEXT MORNING"
                                                style = "label_small"
                                                color = "on_surface_variant"
                                            }
                                        }
                                        if {
                                            when = day == today_day && l.end < 0 && !locked
                                            button {
                                                label = "Start the clock"
                                                icon = "PlayArrow"
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    navigate {
                                                        screen = "timesheet/shift"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // length: hours and minutes from the native time picker.
                                if {
                                    when = l.component == "length"
                                    column {
                                        scale = pressed ? 0.92 : 1
                                        animate = press
                                        on_click {
                                            if {
                                                when = !locked
                                                set {
                                                    name = "picking_line"
                                                    value = find(entries[at].lines, "made", l.made)
                                                }
                                                set {
                                                    name = "picked"
                                                    value = l.minutes
                                                }
                                                set {
                                                    name = "picking_field"
                                                    value = "minutes"
                                                }
                                            }
                                        }
                                        row {
                                            for {
                                                over = range(0, len(l.minutes > 0 ? "${floor(l.minutes / 60)}h ${pad("${l.minutes % 60}", 2)}m" : "Tap to set how long"))
                                                as = "p"
                                                animated_content {
                                                    key = substr(l.minutes > 0 ? "${floor(l.minutes / 60)}h ${pad("${l.minutes % 60}", 2)}m" : "Tap to set how long", p, p + 1)
                                                    as = "shown"
                                                    enter = ["slide_up", "fade"]
                                                    exit = ["slide_up", "fade"]
                                                    animate = roll
                                                    text {
                                                        value = shown
                                                        style = l.minutes > 0 ? "display_small" : "body_large"
                                                        color = l.minutes > 0 ? "on_surface" : "on_surface_variant"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // number, name and text: the value, or what to tap; the sheet writes it.
                                if {
                                    when = l.component == "number" || l.component == "name" || l.component == "text"
                                    column {
                                        scale = pressed ? 0.92 : 1
                                        animate = press
                                        on_click {
                                            if {
                                                when = !locked
                                                set {
                                                    name = "editing_line"
                                                    value = find(entries[at].lines, "made", l.made)
                                                }
                                                set {
                                                    name = "draft"
                                                    value = l.component == "number" ? l.number : l.text
                                                }
                                                set {
                                                    name = "suggestions"
                                                    value = []
                                                }
                                                for {
                                                    over = entries
                                                    as = "e"
                                                    for {
                                                        over = e.lines
                                                        as = "other"
                                                        if {
                                                            when = l.component == "name" && other.name == l.name && other.text != "" && index_of(suggestions, other.text) < 0
                                                            set {
                                                                name = "suggestions"
                                                                value = append(suggestions, other.text)
                                                            }
                                                        }
                                                    }
                                                }
                                                set {
                                                    name = "editing"
                                                    value = l.component
                                                }
                                            }
                                        }
                                        text {
                                            value = l.component == "number" ? (l.number != "" ? trim("${l.number} ${l.unit}") : "Tap to add") : l.text != "" ? l.text : l.component == "text" ? "Tap to write" : "Tap to add"
                                            style = (l.component == "number" ? l.number : l.text) != "" ? (l.component == "text" ? "body_large" : "headline_small") : "body_large"
                                            color = (l.component == "number" ? l.number : l.text) != "" ? "on_surface" : "on_surface_variant"
                                        }
                                    }
                                }

                                // items: a chip for each named thing and its amount; Add writes a new one.
                                if {
                                    when = l.component == "items"
                                    flow_row {
                                        spaced_by = 8
                                        for {
                                            over = l.items
                                            as = "thing"
                                            input_chip {
                                                label = "${thing.name} × ${thing.amount}"
                                                selected = true
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    if {
                                                        when = !locked
                                                        set {
                                                            name = "editing_line"
                                                            value = find(entries[at].lines, "made", l.made)
                                                        }
                                                        set {
                                                            name = "editing_item"
                                                            value = thing.made
                                                        }
                                                        set {
                                                            name = "draft_amount"
                                                            value = "${thing.amount}"
                                                        }
                                                        set {
                                                            name = "editing"
                                                            value = "item"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = !locked
                                            input_chip {
                                                label = "Add"
                                                icon = "Add"
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    set {
                                                        name = "editing_line"
                                                        value = find(entries[at].lines, "made", l.made)
                                                    }
                                                    set {
                                                        name = "draft"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "draft_amount"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "suggestions"
                                                        value = []
                                                    }
                                                    for {
                                                        over = entries
                                                        as = "e"
                                                        for {
                                                            over = e.lines
                                                            as = "other"
                                                            if {
                                                                when = other.name == l.name
                                                                for {
                                                                    over = other.items
                                                                    as = "used"
                                                                    if {
                                                                        when = index_of(suggestions, used.name) < 0
                                                                        set {
                                                                            name = "suggestions"
                                                                            value = append(suggestions, used.name)
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    set {
                                                        name = "editing"
                                                        value = "add_item"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // photos: each photo as a picture; Add photo opens the phone's photo picker.
                                if {
                                    when = l.component == "photos"
                                    flow_row {
                                        spaced_by = 8
                                        for {
                                            over = l.items
                                            as = "thing"
                                            image {
                                                url = "${api_url()}/api/timesheet/photo/${thing.photo}"
                                                data = thing.photo == "" && has(thing, "data") ? thing.data : ""
                                                description = "A photo of the work"
                                                content_scale = "crop"
                                                width = 104
                                                height = 104
                                                shape = "large"
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    if {
                                                        when = !locked
                                                        set {
                                                            name = "editing_line"
                                                            value = find(entries[at].lines, "made", l.made)
                                                        }
                                                        set {
                                                            name = "editing_item"
                                                            value = thing.made
                                                        }
                                                        set {
                                                            name = "editing"
                                                            value = "photo"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = !locked
                                            input_chip {
                                                label = "Add photo"
                                                icon = "AddPhotoAlternate"
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    pick_file {
                                                        type = "image"
                                                        into = "picked_file"
                                                        name_into = "picked_name"
                                                    }
                                                    // Kept on the phone as base64 until a send gives it the server's name.
                                                    if {
                                                        when = picked_file != null
                                                        set {
                                                            name = "entries"
                                                            value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, find(entries[at].lines, "made", l.made), merge(l, { items = append(l.items, { made = now(), name = "", amount = 0, done = false, photo = "", original_name = picked_name, data = base64(picked_file) }) })), sent = false, touched = true }))
                                                        }
                                                        set {
                                                            name = "picked_file"
                                                            value = null
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // checklist: a native checkbox for each thing to tick off; Add writes a new one.
                                if {
                                    when = l.component == "checklist"
                                    column {
                                        for {
                                            over = l.items
                                            as = "thing"
                                            row {
                                                align = "center"
                                                spaced_by = 4
                                                checkbox {
                                                    checked = thing.done
                                                    enabled = !locked
                                                    on_change {
                                                        set {
                                                            name = "entries"
                                                            value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, find(entries[at].lines, "made", l.made), merge(l, { items = set_at(l.items, find(l.items, "made", thing.made), merge(thing, { done = it })) })), sent = false, touched = true }))
                                                        }
                                                    }
                                                }
                                                text {
                                                    value = thing.name
                                                    style = "body_large"
                                                    scale = pressed ? 0.92 : 1
                                                    animate = press
                                                    on_click {
                                                        if {
                                                            when = !locked
                                                            set {
                                                                name = "editing_line"
                                                                value = find(entries[at].lines, "made", l.made)
                                                            }
                                                            set {
                                                                name = "editing_item"
                                                                value = thing.made
                                                            }
                                                            set {
                                                                name = "editing"
                                                                value = "check_item"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = !locked
                                            input_chip {
                                                label = "Add"
                                                icon = "Add"
                                                scale = pressed ? 0.92 : 1
                                                animate = press
                                                on_click {
                                                    set {
                                                        name = "editing_line"
                                                        value = find(entries[at].lines, "made", l.made)
                                                    }
                                                    set {
                                                        name = "draft"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "suggestions"
                                                        value = []
                                                    }
                                                    for {
                                                        over = entries
                                                        as = "e"
                                                        for {
                                                            over = e.lines
                                                            as = "other"
                                                            if {
                                                                when = other.name == l.name
                                                                for {
                                                                    over = other.items
                                                                    as = "used"
                                                                    if {
                                                                        when = index_of(suggestions, used.name) < 0 && find(l.items, "name", used.name) < 0
                                                                        set {
                                                                            name = "suggestions"
                                                                            value = append(suggestions, used.name)
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    set {
                                                        name = "editing"
                                                        value = "add_check"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        column {
                            key = "hand_in"
                            spaced_by = 8
                            if {
                                when = locked
                                text {
                                    value = "Handed in at ${clock(entries[at].handed_in)}. Locked for the record."
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                }
                                else {
                                    button {
                                        label = "Hand in the day"
                                        icon = "Send"
                                        enabled = spans > 0 && spans_done
                                        fill_max_width = true
                                        height = 56
                                        scale = pressed ? 0.92 : 1
                                        animate = press
                                        on_click {
                                            set {
                                                name = "entries"
                                                value = set_at(entries, at, merge(entries[at], { handed_in = now(), sent = false, touched = true }))
                                            }
                                            set {
                                                name = "handing_in"
                                                value = true
                                            }
                                        }
                                    }
                                    text {
                                        value = spans > 0 && spans_done ? "Once handed in, it's locked: no more changes." : "Set a start and an end first."
                                        style = "body_small"
                                        color = "on_surface_variant"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    time_picker_dialog {
        visible = picking_field != ""
        title = picking_field == "start" ? "Started at" : picking_field == "end" ? "Finished at" : "How long"
        confirm_label = "Set"
        on_dismiss {
            set {
                name = "picking_field"
                value = ""
            }
        }
        on_confirm {
            set {
                name = "entries"
                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, picking_line, merge(entries[at].lines[picking_line], picking_field == "start" ? { start = picked } : picking_field == "end" ? { end = picked } : { minutes = picked })), sent = false, touched = true }))
            }
            set {
                name = "picking_field"
                value = ""
            }
        }
        time_picker {
            value = picked
            on_change {
                set {
                    name = "picked"
                    value = it
                }
            }
        }
    }

    bottom_sheet {
        visible = adding
        expanded = true
        on_dismiss {
            set {
                name = "adding"
                value = false
            }
        }
        column {
            padding_horizontal = 24
            padding_bottom = 32
            spaced_by = 4
            text {
                value = "Add a line"
                style = "headline_small"
            }
            text {
                value = "Pick its piece, then name it. A line you keep using starts showing up by itself."
                style = "body_medium"
                color = "on_surface_variant"
                padding_bottom = 12
            }
            if {
                when = at >= 0 && at < size(entries)
                for {
                    over = components
                    as = "c"
                    list_item {
                        color = "transparent"
                        headline = c.title
                        supporting = c.about
                        leading {
                            icon {
                                name = c.icon
                            }
                        }
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "line_name"
                                value = ""
                            }
                            set {
                                name = "line_unit"
                                value = ""
                            }
                            set {
                                name = "line_subtracts"
                                value = false
                            }
                            // The lines of this piece the person named before and this entry doesn't have: the ones taken
                            // off it first, then the template's, then other days'.
                            set {
                                name = "line_suggestions"
                                value = []
                            }
                            for {
                                over = entries[at].gone
                                as = "other"
                                if {
                                    when = other.component == c.component && find(line_suggestions, "name", other.name) < 0 && find(entries[at].lines, "name", other.name) < 0
                                    set {
                                        name = "line_suggestions"
                                        value = append(line_suggestions, pick(other, ["name", "unit", "subtracts"]))
                                    }
                                }
                            }
                            for {
                                over = template_lines
                                as = "other"
                                if {
                                    when = other.component == c.component && find(line_suggestions, "name", other.name) < 0 && find(entries[at].lines, "name", other.name) < 0
                                    set {
                                        name = "line_suggestions"
                                        value = append(line_suggestions, pick(other, ["name", "unit", "subtracts"]))
                                    }
                                }
                            }
                            for {
                                over = entries
                                as = "e"
                                for {
                                    over = e.lines
                                    as = "other"
                                    if {
                                        when = other.component == c.component && find(line_suggestions, "name", other.name) < 0 && find(entries[at].lines, "name", other.name) < 0
                                        set {
                                            name = "line_suggestions"
                                            value = append(line_suggestions, pick(other, ["name", "unit", "subtracts"]))
                                        }
                                    }
                                }
                            }
                            set {
                                name = "adding"
                                value = false
                            }
                            set {
                                name = "naming"
                                value = c.component
                            }
                        }
                    }
                }
            }
        }
    }

    bottom_sheet {
        visible = naming != ""
        on_dismiss {
            set {
                name = "naming"
                value = ""
            }
        }
        column {
            padding_horizontal = 24
            padding_bottom = 32
            spaced_by = 16
            text {
                value = naming != "" ? "Name this ${lower(components[find(components, "component", naming)].title)} line" : ""
                style = "headline_small"
            }
            text_field {
                value = line_name
                placeholder = "Its name"
                single_line = true
                filled = true
                no_indicator = true
                shape = "extra_large"
                fill_max_width = true
                on_change {
                    set {
                        name = "line_name"
                        value = it
                    }
                }
            }
            if {
                when = size(line_suggestions) > 0
                flow_row {
                    spaced_by = 8
                    for {
                        over = line_suggestions
                        as = "s"
                        suggestion_chip {
                            outline_width = 0
                            container_color = "surface_container_high"
                            label = s.name
                            scale = pressed ? 0.92 : 1
                            animate = press
                            on_click {
                                set {
                                    name = "line_name"
                                    value = s.name
                                }
                                set {
                                    name = "line_unit"
                                    value = s.unit
                                }
                                set {
                                    name = "line_subtracts"
                                    value = s.subtracts
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = naming == "number"
                text_field {
                    value = line_unit
                    placeholder = "Its unit, if it has one"
                    single_line = true
                    filled = true
                    no_indicator = true
                    shape = "extra_large"
                    fill_max_width = true
                    on_change {
                        set {
                            name = "line_unit"
                            value = it
                        }
                    }
                }
            }
            if {
                when = naming == "length"
                row {
                    fill_max_width = true
                    align = "center"
                    text {
                        weight = 1
                        value = "Take it off the hours worked"
                        style = "body_large"
                    }
                    switch {
                        unchecked_border_color = "transparent"
                        unchecked_track_color = "surface_container_highest"
                        checked = line_subtracts
                        on_change {
                            set {
                                name = "line_subtracts"
                                value = it
                            }
                        }
                    }
                }
            }
            button {
                label = "Add"
                fill_max_width = true
                height = 56
                enabled = trim(line_name) != "" && at >= 0 && at < size(entries) && find(entries[at].lines, "name", trim(line_name)) < 0
                scale = pressed ? 0.92 : 1
                animate = press
                on_click {
                    set {
                        name = "entries"
                        value = set_at(entries, at, merge(entries[at], { lines = append(entries[at].lines, { component = naming, name = trim(line_name), unit = trim(line_unit), subtracts = line_subtracts, made = now(), start = -1, end = -1, minutes = 0, number = "", text = "", items = [], gone_items = [], kept = false }), sent = false, touched = true }))
                    }
                    set {
                        name = "naming"
                        value = ""
                    }
                }
            }
        }
    }

    // The sheet each component writes in: a number, a name, text, a new or changed item, or a photo to take off.
    bottom_sheet {
        visible = editing != ""
        on_dismiss {
            set {
                name = "editing"
                value = ""
            }
        }
        if {
            when = at >= 0 && at < size(entries) && editing_line >= 0 && editing_line < size(entries[at].lines)
            column {
                padding_horizontal = 24
                padding_bottom = 32
                spaced_by = 16
                ime_padding = true
                text {
                    value = editing == "add_item" || editing == "add_check" ? "Add to ${lower(entries[at].lines[editing_line].name)}" : entries[at].lines[editing_line].name
                    style = "headline_small"
                }
                // A note keeps Enter for a new line, so its field has no on_submit.
                if {
                    when = editing == "text"
                    text_field {
                        value = draft
                        placeholder = "Write here"
                        filled = true
                        no_indicator = true
                        shape = "extra_large"
                        fill_max_width = true
                        on_change {
                            set {
                                name = "draft"
                                value = it
                            }
                        }
                    }
                }
                if {
                    when = editing == "number" || editing == "name" || editing == "add_item" || editing == "add_check"
                    text_field {
                        value = draft
                        placeholder = editing == "number" ? (entries[at].lines[editing_line].unit != "" ? "How many ${entries[at].lines[editing_line].unit}" : "Amount") : "Name"
                        single_line = true
                        keyboard = editing == "number" ? "number" : "text"
                        filled = true
                        no_indicator = true
                        shape = "extra_large"
                        fill_max_width = true
                        on_change {
                            set {
                                name = "draft"
                                value = it
                            }
                        }
                        // Enter saves a name or a number, as Save does.
                        on_submit {
                            if {
                                when = editing == "name" || (editing == "number" && (draft == "" || number(draft) != null))
                                set {
                                    name = "entries"
                                    value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], editing == "number" ? { number = trim(draft) } : { text = trim(draft) })), sent = false, touched = true }))
                                }
                                set {
                                    name = "editing"
                                    value = ""
                                }
                            }
                        }
                    }
                }
                if {
                    when = size(suggestions) > 0 && (editing == "name" || editing == "add_item" || editing == "add_check")
                    flow_row {
                        spaced_by = 8
                        for {
                            over = suggestions
                            as = "s"
                            suggestion_chip {
                                outline_width = 0
                                container_color = "surface_container_high"
                                label = s
                                scale = pressed ? 0.92 : 1
                                animate = press
                                on_click {
                                    set {
                                        name = "draft"
                                        value = s
                                    }
                                }
                            }
                        }
                    }
                }
                if {
                    when = editing == "add_item" || editing == "item"
                    text_field {
                        value = draft_amount
                        placeholder = "How many"
                        single_line = true
                        keyboard = "number"
                        filled = true
                        no_indicator = true
                        shape = "extra_large"
                        fill_max_width = true
                        on_change {
                            set {
                                name = "draft_amount"
                                value = it
                            }
                        }
                    }
                }
                if {
                    when = editing == "photo"
                    image {
                        url = "${api_url()}/api/timesheet/photo/${entries[at].lines[editing_line].items[max(find(entries[at].lines[editing_line].items, "made", editing_item), 0)].photo}"
                        description = "The photo"
                        content_scale = "crop"
                        fill_max_width = true
                        height = 280
                        shape = "large"
                    }
                }
                if {
                    when = editing == "number" || editing == "name" || editing == "text"
                    button {
                        label = "Save"
                        fill_max_width = true
                        height = 56
                        enabled = editing != "number" || draft == "" || number(draft) != null
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "entries"
                                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], editing == "number" ? { number = trim(draft) } : { text = trim(draft) })), sent = false, touched = true }))
                            }
                            set {
                                name = "editing"
                                value = ""
                            }
                        }
                    }
                }
                if {
                    when = editing == "add_item"
                    button {
                        label = "Add"
                        fill_max_width = true
                        height = 56
                        enabled = trim(draft) != "" && number(draft_amount) != null && number(draft_amount) > 0
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "entries"
                                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], { items = append(entries[at].lines[editing_line].items, { made = now(), name = trim(draft), amount = number(draft_amount), done = false, photo = "" }) })), sent = false, touched = true }))
                            }
                            set {
                                name = "editing"
                                value = ""
                            }
                        }
                    }
                }
                if {
                    when = editing == "add_check"
                    button {
                        label = "Add"
                        fill_max_width = true
                        height = 56
                        enabled = trim(draft) != ""
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "entries"
                                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], { items = append(entries[at].lines[editing_line].items, { made = now(), name = trim(draft), amount = 0, done = false, photo = "" }) })), sent = false, touched = true }))
                            }
                            set {
                                name = "editing"
                                value = ""
                            }
                        }
                    }
                }
                if {
                    when = editing == "item"
                    button {
                        label = "Save"
                        fill_max_width = true
                        height = 56
                        enabled = number(draft_amount) != null && number(draft_amount) > 0
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "entries"
                                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], { items = set_at(entries[at].lines[editing_line].items, find(entries[at].lines[editing_line].items, "made", editing_item), merge(entries[at].lines[editing_line].items[find(entries[at].lines[editing_line].items, "made", editing_item)], { amount = number(draft_amount) })) })), sent = false, touched = true }))
                            }
                            set {
                                name = "editing"
                                value = ""
                            }
                        }
                    }
                }
                if {
                    when = editing == "item" || editing == "photo" || editing == "check_item"
                    text_button {
                        label = "Take it off"
                        icon = "Delete"
                        scale = pressed ? 0.92 : 1
                        animate = press
                        on_click {
                            set {
                                name = "entries"
                                value = set_at(entries, at, merge(entries[at], { lines = set_at(entries[at].lines, editing_line, merge(entries[at].lines[editing_line], { items = remove_at(entries[at].lines[editing_line].items, find(entries[at].lines[editing_line].items, "made", editing_item)), gone_items = append(entries[at].lines[editing_line].gone_items, entries[at].lines[editing_line].items[find(entries[at].lines[editing_line].items, "made", editing_item)]) })), sent = false, touched = true }))
                            }
                            set {
                                name = "editing"
                                value = ""
                            }
                        }
                    }
                }
            }
        }
    }
}
