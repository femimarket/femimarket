screen "carer_rota" {
    transition {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 600
    }
    load {
        login {
        }
    }
    seed = "#00897B"
    state "day_names" {
        value = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    }
    state "rota_id" {
        value = 0
    }
    state "day" {
        value = today()
    }
    state "slot" {
        value = (weekday(today()) - 1) * 5
    }
    state "reload" {
        value = 0
    }
    state "rota" {
        value = []
    }
    state "shifts" {
        value = []
    }
    state "partners" {
        value = []
    }
    state "slots" {
        value = []
    }
    state "personal" {
        value = []
    }
    state "meta" {
        value = []
    }
    state "rows" {
        value = 0
    }
    state "cells" {
        value = []
    }
    state "chosen" {
        value = null
    }
    state "date_dialog" {
        value = false
    }
    state "dp_per_ms" {
        value = 4.5 / 60000
    }
    state "fit" {
        value = 0
    }
    state "lane_height" {
        value = 86
    }
    state "scale" {
        value = 4.5 / 60000
    }
    state "step_ms" {
        value = 1800000
    }
    state "has_labels" {
        value = false
    }
    state "label_width" {
        value = 0
    }
    state "drag_index" {
        value = -1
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

    effect {
        keys = [rota_id, reload]
        set {
            name = "rota"
            value = []
        }
        set {
            name = "cells"
            value = []
        }
        set {
            name = "has_labels"
            value = false
        }
        set {
            name = "label_width"
            value = 0
        }
        set {
            name = "rows"
            value = 0
        }
        if {
            when = rota_id == 0
            call {
                name = "care.list_rota"
                into = "all_rotas"
            }
            if {
                when = size(all_rotas) > 0
                set {
                    name = "rota_id"
                    value = last(all_rotas).id
                }
            }
            else {
                call {
                    name = "care.list_rota"
                    into = "rota"
                    id = rota_id
                    ops = ["id_eq"]
                }
                call {
                    name = "care.list_shift"
                    into = "shifts"
                    rota_id = rota_id
                    ops = ["rota_id_eq"]
                }
                set {
                    name = "slots"
                    value = []
                }
                for {
                    over = range(0, size(shifts))
                    as = "index"
                    if {
                        when = find(slots, "id", shifts[index].slot_id) == -1
                        call {
                            name = "care.list_slot"
                            into = "slot_rows"
                            id = shifts[index].slot_id
                            ops = ["id_eq"]
                        }
                        for {
                            over = range(0, size(slot_rows))
                            as = "row"
                            set {
                                name = "slots"
                                value = append(slots, slot_rows[row])
                            }
                        }
                    }
                }
                call {
                    name = "user.list_personal"
                    into = "personal"
                }
                call {
                    name = "user.list_meta"
                    into = "meta"
                }
                set {
                    name = "partners"
                    value = []
                }
                for {
                    over = range(0, size(shifts))
                    as = "index"
                    set {
                        name = "partner"
                        value = -1
                    }
                    for {
                        over = range(0, size(shifts))
                        as = "other"
                        if {
                            when = shifts[other].slot_id == shifts[index].slot_id && shifts[other].staff_id != shifts[index].staff_id && partner == -1
                            set {
                                name = "partner"
                                value = other
                            }
                        }
                    }
                    set {
                        name = "partners"
                        value = append(partners, partner)
                    }
                }
                set {
                    name = "row_ids"
                    value = []
                }
                for {
                    over = range(0, size(shifts))
                    as = "index"
                    for {
                        over = [find(slots, "id", shifts[index].slot_id)]
                        as = "s"
                        if {
                            when = floor(masked(slots[s].availability, 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE) / 5) == floor(slot / 5)
                            for {
                                over = [shifts[index].staff_id]
                                as = "user"
                                if {
                                    when = index_of(row_ids, user) == -1
                                    set {
                                        name = "row_ids"
                                        value = append(row_ids, user)
                                    }
                                    for {
                                        over = [find(personal, "user_id", user)]
                                        as = "carer"
                                        set {
                                            name = "cells"
                                            value = append(cells, { row = size(row_ids) - 1, start_ms = 0, id = "carer-${user}", end_ms = 0, label = carer == -1 ? "" : personal[carer].first_name })
                                        }
                                    }
                                }
                                set {
                                    name = "cells"
                                    value = append(cells, { row = index_of(row_ids, user), start_ms = floor(shifts[index].start_time / 60) * 60000, id = "${index}", end_ms = floor(shifts[index].end_time / 60) * 60000, label = "" })
                                }
                            }
                        }
                    }
                }
                set {
                    name = "rows"
                    value = size(row_ids)
                }
                set {
                    name = "has_labels"
                    value = false
                }
                for {
                    over = cells
                    as = "cell"
                    if {
                        when = cell.start_ms == 0 && !blank(cell.label)
                        set {
                            name = "has_labels"
                            value = true
                        }
                    }
                }
                set {
                    name = "label_width"
                    value = has_labels ? 96 : 0
                }
            }
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Rota"
            subtitle = "${day_names[floor((slot) / 5)]} ${date_text(day)}"
            back = back_count() > 1
            tone = "primary_container"
            actions {
                icon_button {
                    icon = "CalendarMonth"
                    description = "Pick a date"
                    on_click {
                        set {
                            name = "date_dialog"
                            value = true
                        }
                    }
                }
                if {
                    when = me_type() == USER_LIST_ID_USER_TYPE_MANAGEMENT
                    icon_button {
                        icon = "AutoAwesome"
                        on_click {
                            navigate {
                                screen = "care/account"
                            }
                        }
                    }
                }
            }
        }
        floating_action_button {
            fab {
                icon = "Chat"
                description = "Chat"
                on_click {
                    navigate {
                        screen = "care/chat"
                        a = 0
                        b = "b = 0"
                    }
                }
            }
        }
        column {
            fill_max_size = true
            column {
                fill_max_width = true
                weight = 1
                effect {
                    keys = [fit]
                    scroll_to {
                        scroll = "across"
                        offset = 25200000 * scale
                    }
                }
                row {
                    weight = 1
                    fill_max_width = true
                    box {
                        weight = 1
                        fill_max_height = true
                        scroll_x = "across"
                        scroll_y = "down"
                        on_zoom {
                            set {
                                name = "dp_per_ms"
                                value = max(0.5 / 60000, min(120 / 60000, scale * it))
                            }
                            set {
                                name = "scale"
                                value = max(dp_per_ms, fit)
                            }
                            set {
                                name = "step_ms"
                                value = 7200000
                            }
                            for {
                                over = [7200000, 3600000, 1800000, 900000, 300000, 60000]
                                as = "candidate"
                                if {
                                    when = candidate * scale >= 90
                                    set {
                                        name = "step_ms"
                                        value = candidate
                                    }
                                }
                            }
                        }
                        measure {
                            on_measure {
                                set {
                                    name = "fit"
                                    value = 0
                                }
                                set {
                                    name = "lane_height"
                                    value = 86
                                }
                                set {
                                    name = "measured"
                                    value = 0
                                }
                                for {
                                    over = cells
                                    as = "cell"
                                    if {
                                        when = cell.start_ms > 0
                                        set {
                                            name = "fit"
                                            value = max(fit, (max(max(it[5 * measured].width + it[5 * measured + 1].width, it[5 * measured + 2].width + it[5 * measured + 3].width), it[5 * measured + 4].width) + 44) / (cell.end_ms - cell.start_ms))
                                        }
                                        set {
                                            name = "lane_height"
                                            value = max(lane_height, max(it[5 * measured].height, it[5 * measured + 1].height) + max(it[5 * measured + 2].height, it[5 * measured + 3].height) + 22)
                                        }
                                        set {
                                            name = "measured"
                                            value = measured + 1
                                        }
                                    }
                                }
                                set {
                                    name = "lane_height"
                                    value = round(lane_height)
                                }
                                set {
                                    name = "scale"
                                    value = max(dp_per_ms, fit)
                                }
                                set {
                                    name = "step_ms"
                                    value = 7200000
                                }
                                for {
                                    over = [7200000, 3600000, 1800000, 900000, 300000, 60000]
                                    as = "candidate"
                                    if {
                                        when = candidate * scale >= 90
                                        set {
                                            name = "step_ms"
                                            value = candidate
                                        }
                                    }
                                }
                            }
                            for {
                                over = cells
                                as = "cell"
                                if {
                                    when = cell.start_ms > 0
                                    box {
                                        for {
                                            over = [number(cell.id)]
                                            as = "index"
                                            for {
                                                over = [find(slots, "id", shifts[index].slot_id)]
                                                as = "s"
                                                for {
                                                    over = [s == -1 ? -1 : find(personal, "user_id", slots[s].user_id)]
                                                    as = "su"
                                                    text {
                                                        value = su == -1 ? "" : personal[su].first_name
                                                        style = "label_medium"
                                                        font_weight = "semibold"
                                                        color = "on_tertiary_container"
                                                        max_lines = 1
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    box {
                                        for {
                                            over = [number(cell.id)]
                                            as = "index"
                                            for {
                                                over = [find(slots, "id", shifts[index].slot_id)]
                                                as = "s"
                                                for {
                                                    over = [s == -1 ? 0 : floor(shifts[index].start_time / 60) - (floor(shifts[index].end_time / 60) - slots[s].duration_mins)]
                                                    as = "late"
                                                    if {
                                                        when = late > 0
                                                        badge {
                                                            label = "+${late}m"
                                                            font = "monospace"
                                                            color = "error"
                                                            content_color = "on_error"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    box {
                                        for {
                                            over = [number(cell.id)]
                                            as = "index"
                                            for {
                                                over = [partners[index] == -1 ? -1 : find(personal, "user_id", shifts[partners[index]].staff_id)]
                                                as = "partner_name"
                                                column {
                                                    text {
                                                        value = "${clock_minutes(cell.start_ms / 60000)}–${clock_minutes(cell.end_ms / 60000)}"
                                                        style = "label_small"
                                                        font = "monospace"
                                                        color = "on_tertiary_container"
                                                        max_lines = 1
                                                    }
                                                    if {
                                                        when = partner_name != -1
                                                        suggestion_chip {
                                                            label = personal[partner_name].first_name
                                                            on_click {
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    box {
                                        for {
                                            over = [number(cell.id)]
                                            as = "index"
                                            for {
                                                over = [find(meta, "user_id", shifts[index].staff_id)]
                                                as = "m"
                                                for {
                                                    over = [partners[index] == -1 ? -1 : find(meta, "user_id", shifts[partners[index]].staff_id)]
                                                    as = "pm"
                                                    if {
                                                        when = m != -1 && pm != -1 && meta[m].transport == USER_LIST_META_TRANSPORT_PUBLIC && meta[pm].transport != USER_LIST_META_TRANSPORT_PUBLIC
                                                        badge {
                                                            label = "lift"
                                                            color = "tertiary"
                                                            content_color = "on_tertiary"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    text {
                                        value = cell.label
                                        style = "label_medium"
                                        font_weight = "semibold"
                                        max_lines = 1
                                    }
                                }
                            }
                        }
                        box {
                            width = label_width + 86400000 * scale
                            height = 32 + rows * lane_height
                            for {
                                over = range(0, 86400000 / step_ms)
                                as = "tick"
                                box {
                                    offset_x = label_width + tick * step_ms * scale
                                    offset_y = 32
                                    width = 1
                                    height = rows * lane_height
                                    background = "outline_variant"
                                }
                            }
                            for {
                                over = range(0, rows)
                                as = "lane"
                                box {
                                    offset_y = 32 + lane * lane_height
                                    fill_max_width = true
                                    height = 1
                                    background = "outline_variant"
                                }
                            }
                            for {
                                over = cells
                                as = "cell"
                                if {
                                    when = cell.start_ms > 0
                                    box {
                                        offset_x = label_width + cell.start_ms * scale
                                        offset_y = 32 + cell.row * lane_height + 3
                                        width = (cell.end_ms - cell.start_ms) * scale
                                        height = lane_height - 6
                                        shape = "rounded:6"
                                        background = "tertiary_container"
                                        border = 1
                                        border_color = "on_tertiary_container@0.3"
                                        box {
                                            margin_horizontal = 14
                                            fill_max_size = true
                                            content_align = "center_start"
                                            drag = "horizontal"
                                            on_click {
                                                set {
                                                    name = "chosen"
                                                    value = cell
                                                }
                                            }
                                            on_drag_start {
                                                set {
                                                    name = "drag_index"
                                                    value = find(cells, "id", cell.id)
                                                }
                                                set {
                                                    name = "drag_start"
                                                    value = cell.start_ms
                                                }
                                                set {
                                                    name = "drag_end"
                                                    value = cell.end_ms
                                                }
                                                set {
                                                    name = "drag_acc"
                                                    value = 0
                                                }
                                            }
                                            on_drag {
                                                set {
                                                    name = "drag_acc"
                                                    value = drag_acc + delta_x
                                                }
                                                for {
                                                    over = [max(0, min(86400000 - (drag_end - drag_start), drag_start + round(drag_acc / scale)))]
                                                    as = "moved"
                                                    set {
                                                        name = "cells"
                                                        value = set_at(cells, drag_index, put(put(cells[drag_index], "start_ms", moved), "end_ms", moved + drag_end - drag_start))
                                                    }
                                                }
                                            }
                                            text {
                                                value = cell.label
                                                style = "label_medium"
                                                font_weight = "semibold"
                                                color = "on_tertiary_container"
                                                max_lines = 1
                                            }
                                            box {
                                                align = "top_start"
                                                padding = 4
                                                for {
                                                    over = [number(cell.id)]
                                                    as = "index"
                                                    for {
                                                        over = [find(slots, "id", shifts[index].slot_id)]
                                                        as = "s"
                                                        for {
                                                            over = [s == -1 ? -1 : find(personal, "user_id", slots[s].user_id)]
                                                            as = "su"
                                                            text {
                                                                value = su == -1 ? "" : personal[su].first_name
                                                                style = "label_medium"
                                                                font_weight = "semibold"
                                                                color = "on_tertiary_container"
                                                                max_lines = 1
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            box {
                                                align = "top_end"
                                                padding = 4
                                                for {
                                                    over = [number(cell.id)]
                                                    as = "index"
                                                    for {
                                                        over = [find(slots, "id", shifts[index].slot_id)]
                                                        as = "s"
                                                        for {
                                                            over = [s == -1 ? 0 : floor(shifts[index].start_time / 60) - (floor(shifts[index].end_time / 60) - slots[s].duration_mins)]
                                                            as = "late"
                                                            if {
                                                                when = late > 0
                                                                badge {
                                                                    label = "+${late}m"
                                                                    font = "monospace"
                                                                    color = "error"
                                                                    content_color = "on_error"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            box {
                                                align = "bottom_start"
                                                padding = 4
                                                for {
                                                    over = [number(cell.id)]
                                                    as = "index"
                                                    for {
                                                        over = [partners[index] == -1 ? -1 : find(personal, "user_id", shifts[partners[index]].staff_id)]
                                                        as = "partner_name"
                                                        column {
                                                            text {
                                                                value = "${clock_minutes(cell.start_ms / 60000)}–${clock_minutes(cell.end_ms / 60000)}"
                                                                style = "label_small"
                                                                font = "monospace"
                                                                color = "on_tertiary_container"
                                                                max_lines = 1
                                                            }
                                                            if {
                                                                when = partner_name != -1
                                                                suggestion_chip {
                                                                    label = personal[partner_name].first_name
                                                                    on_click {
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            box {
                                                align = "bottom_end"
                                                padding = 4
                                                for {
                                                    over = [number(cell.id)]
                                                    as = "index"
                                                    for {
                                                        over = [find(meta, "user_id", shifts[index].staff_id)]
                                                        as = "m"
                                                        for {
                                                            over = [partners[index] == -1 ? -1 : find(meta, "user_id", shifts[partners[index]].staff_id)]
                                                            as = "pm"
                                                            if {
                                                                when = m != -1 && pm != -1 && meta[m].transport == USER_LIST_META_TRANSPORT_PUBLIC && meta[pm].transport != USER_LIST_META_TRANSPORT_PUBLIC
                                                                badge {
                                                                    label = "lift"
                                                                    color = "tertiary"
                                                                    content_color = "on_tertiary"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            for {
                                                over = [number(cell.id)]
                                                as = "index"
                                                menu {
                                                    expanded = chosen != null && chosen.id == cell.id && index != null
                                                    on_dismiss {
                                                        set {
                                                            name = "chosen"
                                                            value = null
                                                        }
                                                    }
                                                    for {
                                                        over = [{ label = "Clock in", link = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN }, { label = "Clock out", link = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT }]
                                                        as = "choice"
                                                        item {
                                                            label = choice.label
                                                            on_click {
                                                                set {
                                                                    name = "chosen"
                                                                    value = null
                                                                }
                                                                navigate {
                                                                    screen = "care/chat"
                                                                    a = shifts[index].id
                                                                    b = "b = ${choice.link}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        box {
                                            align = "center_start"
                                            width = 14
                                            fill_max_height = true
                                            background = "on_tertiary_container@0.2"
                                            content_align = "center"
                                            drag = "horizontal"
                                            on_drag_start {
                                                set {
                                                    name = "drag_index"
                                                    value = find(cells, "id", cell.id)
                                                }
                                                set {
                                                    name = "drag_start"
                                                    value = cell.start_ms
                                                }
                                                set {
                                                    name = "drag_end"
                                                    value = cell.end_ms
                                                }
                                                set {
                                                    name = "drag_acc"
                                                    value = 0
                                                }
                                            }
                                            on_drag {
                                                set {
                                                    name = "drag_acc"
                                                    value = drag_acc + delta_x
                                                }
                                                for {
                                                    over = [max(0, min(drag_end - 300000, drag_start + round(drag_acc / scale)))]
                                                    as = "moved"
                                                    set {
                                                        name = "cells"
                                                        value = set_at(cells, drag_index, put(cells[drag_index], "start_ms", moved))
                                                    }
                                                }
                                            }
                                            box {
                                                width = 2
                                                height = 14
                                                shape = "rounded:1"
                                                background = "on_tertiary_container"
                                            }
                                        }
                                        box {
                                            align = "center_end"
                                            width = 14
                                            fill_max_height = true
                                            background = "on_tertiary_container@0.2"
                                            content_align = "center"
                                            drag = "horizontal"
                                            on_drag_start {
                                                set {
                                                    name = "drag_index"
                                                    value = find(cells, "id", cell.id)
                                                }
                                                set {
                                                    name = "drag_start"
                                                    value = cell.start_ms
                                                }
                                                set {
                                                    name = "drag_end"
                                                    value = cell.end_ms
                                                }
                                                set {
                                                    name = "drag_acc"
                                                    value = 0
                                                }
                                            }
                                            on_drag {
                                                set {
                                                    name = "drag_acc"
                                                    value = drag_acc + delta_x
                                                }
                                                for {
                                                    over = [max(drag_start + 300000, min(86400000, drag_end + round(drag_acc / scale)))]
                                                    as = "moved"
                                                    set {
                                                        name = "cells"
                                                        value = set_at(cells, drag_index, put(cells[drag_index], "end_ms", moved))
                                                    }
                                                }
                                            }
                                            box {
                                                width = 2
                                                height = 14
                                                shape = "rounded:1"
                                                background = "on_tertiary_container"
                                            }
                                        }
                                    }
                                }
                            }
                            box {
                                offset_y = scroll_offset("down")
                                fill_max_width = true
                                height = 32
                                background = "surface"
                            }
                            box {
                                offset_y = 32 + scroll_offset("down")
                                fill_max_width = true
                                height = 1
                                background = "outline_variant"
                            }
                            for {
                                over = range(0, 86400000 / step_ms)
                                as = "tick"
                                text {
                                    value = clock_minutes(tick * step_ms / 60000)
                                    style = "label_medium"
                                    color = "on_surface_variant"
                                    offset_x = label_width + tick * step_ms * scale + 4
                                    offset_y = 6 + scroll_offset("down")
                                }
                                box {
                                    offset_x = label_width + tick * step_ms * scale
                                    offset_y = 24 + scroll_offset("down")
                                    width = 2
                                    height = 8
                                    background = "on_surface_variant@0.5"
                                }
                            }
                            if {
                                when = has_labels
                                box {
                                    offset_x = scroll_offset("across")
                                    offset_y = scroll_offset("down")
                                    width = 96
                                    height = 32
                                    background = "surface_variant"
                                }
                                for {
                                    over = range(0, rows)
                                    as = "lane"
                                    box {
                                        offset_x = scroll_offset("across")
                                        offset_y = 32 + lane * lane_height
                                        width = 96
                                        height = lane_height
                                        background = "surface_variant"
                                        box {
                                            fill_max_size = true
                                            padding_horizontal = 8
                                            content_align = "center_start"
                                            for {
                                                over = cells
                                                as = "cell"
                                                if {
                                                    when = cell.row == lane && cell.start_ms == 0
                                                    text {
                                                        value = cell.label
                                                        style = "title_small"
                                                        color = "on_surface"
                                                        max_lines = 1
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
                        when = scroll_max("down") > 0
                        vertical_slider {
                            value = scroll_offset("down") / scroll_max("down")
                            fill_max_height = true
                            on_change {
                                scroll_to {
                                    scroll = "down"
                                    offset = it * scroll_max("down")
                                }
                            }
                        }
                    }
                }
                if {
                    when = scroll_max("across") > 0
                    slider {
                        value = scroll_offset("across")
                        min = 0
                        max = scroll_max("across")
                        fill_max_width = true
                        on_change {
                            scroll_to {
                                scroll = "across"
                                offset = it
                            }
                        }
                    }
                }
            }
            if {
                when = chosen != null
                for {
                    over = [number(chosen.id)]
                    as = "index"
                    for {
                        over = [find(slots, "id", shifts[index].slot_id)]
                        as = "s"
                        for {
                            over = [s == -1 ? -1 : find(personal, "user_id", slots[s].user_id)]
                            as = "su"
                            row {
                                fill_max_width = true
                                padding = 16
                                arrangement = "space_between"
                                column {
                                    text {
                                        value = su == -1 ? "" : personal[su].first_name
                                        style = "title_medium"
                                    }
                                    text {
                                        value = "${clock_minutes(chosen.start_ms / 60000)}–${clock_minutes(chosen.end_ms / 60000)}${s != -1 && slots[s].staffs_required > 1 ? " · double-up" : ""}"
                                        style = "body_medium"
                                        font = "monospace"
                                    }
                                }
                                box {
                                    on_click {
                                        set {
                                            name = "chosen"
                                            value = null
                                        }
                                    }
                                    text {
                                        value = "close"
                                        style = "label_large"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    date_picker_dialog {
        visible = date_dialog
        value = day
        title = "Which date do you want to see?"
        on_dismiss {
            set {
                name = "date_dialog"
                value = false
            }
        }
        on_confirm {
            set {
                name = "date_dialog"
                value = false
            }
            set {
                name = "day"
                value = it
            }
            set {
                name = "slot"
                value = (weekday(it) - 1) * 5
            }
            call {
                name = "care.list_rota"
                into = "all_rotas"
            }
            set {
                name = "published"
                value = 0
            }
            for {
                over = all_rotas
                as = "r"
                if {
                    when = floor(r.timestamp / 86400000) == floor(it / 86400000)
                    set {
                        name = "published"
                        value = r.id
                    }
                }
            }
            if {
                when = published == 0
                set {
                    name = "cells"
                    value = []
                }
                set {
                    name = "has_labels"
                    value = false
                }
                set {
                    name = "label_width"
                    value = 0
                }
                else {
                    set {
                        name = "rota_id"
                        value = published
                    }
                    set {
                        name = "reload"
                        value = reload + 1
                    }
                }
            }
        }
    }
}
