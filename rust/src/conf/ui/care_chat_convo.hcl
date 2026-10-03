id = 34763
screen "care_chat_convo" {
    load {
        login {
        }
    }
    seed = "#00897B"
    state "day_names" {
        value = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    }
    state "meal_names" {
        value = ["morning", "lunch", "tea", "evening", "night"]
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
    arg "a" {
    }
    state "names" {
        value = {}
    }
    state "title" {
        value = ""
    }
    state "messages" {
        value = []
    }
    state "reactions" {
        value = {}
    }
    state "quotes" {
        value = {}
    }
    state "photos" {
        value = {}
    }
    state "mimes" {
        value = {}
    }
    state "seeded" {
        value = 0
    }
    state "runs" {
        value = []
    }
    state "sending" {
        value = false
    }
    state "loading" {
        value = true
    }
    state "follow" {
        value = true
    }
    state "fresh" {
        value = 0
    }
    state "sheet" {
        value = false
    }
    state "draft" {
        value = ""
    }
    state "reply_to" {
        value = null
    }
    state "clock_in_shift" {
        value = 0
    }
    state "clock_out_shift" {
        value = 0
    }
    state "answering" {
        value = false
    }
    state "bot_id" {
        value = 0
    }
    state "reload" {
        value = 0
    }
    state "read_to" {
        value = 0
    }
    state "shown" {
        value = false
    }
    state "menu_at" {
        value = null
    }
    state "name" {
        value = ""
    }
    effect {
        keys = [reload]
        busy = "loading"
        if {
            when = reload == 0
            call {
                name = "chat.list_read"
                into = "reads"
                user_id = me
                post_id = a
                ops = ["user_id_eq", "post_id_eq"]
            }
            set {
                name = "read_to"
                value = size(reads) == 0 ? 0 : reads[0].timestamp
            }
        }
        call {
            name = "chat.list_reply"
            into = "replies"
            post_id = a
            ops = ["post_id_eq"]
        }
        set {
            name = "comments"
            value = []
        }
        set {
            name = "names"
            value = {}
        }
        for {
            over = replies
            as = "reply"
            call {
                name = "user.list_personal"
                into = "sender_rows"
                user_id = reply.user_id
                ops = ["user_id_eq"]
            }
            if {
                when = size(sender_rows) > 0 && sender_rows[0].first_name != ""
                set {
                    name = "names"
                    value = put(names, "${reply.user_id}", "${sender_rows[0].first_name} ${sender_rows[0].last_name}")
                }
            }
            call {
                name = "http.text"
                into = "body"
                url = "${api_url()}/care/${reply.asset_id}.txt"
            }
            for {
                over = split(body, chr(30))
                as = "comment"
                if {
                    when = comment != ""
                    set {
                        name = "comments"
                        value = append(comments, { sender = reply.user_id, time = number(first(split(comment, chr(31)))), fields = split(comment, chr(31)) })
                    }
                }
            }
        }
        set {
            name = "comments"
            value = sort_by(comments, "time")
        }
        set {
            name = "messages"
            value = []
        }
        set {
            name = "reactions"
            value = {}
        }
        set {
            name = "quotes"
            value = {}
        }
        set {
            name = "photos"
            value = {}
        }
        set {
            name = "title"
            value = ""
        }
        for {
            over = comments
            as = "c"
            for {
                over = [c.fields]
                as = "fields"
                for {
                    over = [number(fields[13])]
                    as = "quoted"
                    for {
                        over = [quoted == 0 ? -1 : find(messages, "time", quoted)]
                        as = "target"
                        if {
                            when = fields[12] != ""
                            set {
                                name = "reactions"
                                value = put(reactions, "${target}", fields[12])
                            }
                            else {
                                if {
                                    when = quoted != 0
                                    set {
                                        name = "quotes"
                                        value = put(quotes, "${size(messages)}", target)
                                    }
                                }
                                set {
                                    name = "attached"
                                    value = []
                                }
                                for {
                                    over = range(2, 12)
                                    as = "f"
                                    if {
                                        when = number(fields[f]) != 0
                                        set {
                                            name = "attached"
                                            value = append(attached, number(fields[f]))
                                        }
                                    }
                                }
                                if {
                                    when = size(attached) > 0
                                    set {
                                        name = "photos"
                                        value = put(photos, "${size(messages)}", attached)
                                    }
                                }
                                if {
                                    when = size(messages) == 0
                                    set {
                                        name = "title"
                                        value = fields[1]
                                    }
                                }
                                set {
                                    name = "messages"
                                    value = append(messages, { time = number(fields[0]), sender = c.sender, text = fields[1] })
                                }
                            }
                        }
                    }
                }
            }
        }
        set {
            name = "seeded"
            value = size(messages)
        }
        set {
            name = "runs"
            value = []
        }
        for {
            over = range(0, size(messages))
            as = "i"
            if {
                when = i == 0 || messages[i - 1].sender != messages[i].sender
                set {
                    name = "runs"
                    value = append(runs, i)
                }
            }
        }
        for {
            over = keys(photos)
            as = "at"
            for {
                over = get(photos, at)
                as = "photo"
                if {
                    when = !has(mimes, "${photo}")
                    call {
                        name = "asset.list_file"
                        into = "files"
                        id = photo
                        ops = ["id_eq"]
                    }
                    set {
                        name = "mimes"
                        value = put(mimes, "${photo}", files[0].mime)
                    }
                }
            }
        }
        set {
            name = "shown"
            value = true
        }
        if {
            when = reload == 0
            call {
                name = "graph.list_link"
                into = "links"
                a_id = a
                ops = ["a_id_eq"]
            }
            call {
                name = "graph.list_link"
                into = "clock_ins"
                link_type = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN
                ops = ["link_type_eq"]
            }
            call {
                name = "graph.list_link"
                into = "clock_outs"
                link_type = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT
                ops = ["link_type_eq"]
            }
            set {
                name = "shift_id"
                value = 0
            }
            for {
                over = links
                as = "l"
                if {
                    when = l.link_type == GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
                    set {
                        name = "shift_id"
                        value = l.b_id
                    }
                }
            }
            set {
                name = "clock_in"
                value = -1
            }
            set {
                name = "clock_out"
                value = -1
            }
            for {
                over = range(0, size(links))
                as = "i"
                if {
                    when = links[i].link_type == GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT && clock_in == -1 && find(clock_ins, "a_id", links[i].b_id) != -1
                    set {
                        name = "clock_in"
                        value = i
                    }
                }
                if {
                    when = links[i].link_type == GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT && clock_out == -1 && find(clock_outs, "a_id", links[i].b_id) != -1
                    set {
                        name = "clock_out"
                        value = i
                    }
                }
            }
            set {
                name = "clock_in_shift"
                value = clock_in == -1 ? 0 : shift_id
            }
            set {
                name = "clock_out_shift"
                value = clock_out == -1 ? 0 : shift_id
            }
            set {
                name = "bot_id"
                value = clock_in != -1 ? links[clock_in].b_id : clock_out != -1 ? links[clock_out].b_id : 0
            }
            if {
                when = size(messages) == 0 && shift_id != 0
                call {
                    name = "care.list_shift"
                    into = "shift_rows"
                    id = shift_id
                    ops = ["id_eq"]
                }
                call {
                    name = "care.list_slot"
                    into = "slot_rows"
                    id = shift_rows[0].slot_id
                    ops = ["id_eq"]
                }
                call {
                    name = "user.list_personal"
                    into = "person_rows"
                    user_id = slot_rows[0].user_id
                    ops = ["user_id_eq"]
                }
                for {
                    over = [masked(slot_rows[0].availability, 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)]
                    as = "av"
                    set {
                        name = "name"
                        value = "${clock_in != -1 ? "Clock in" : "Clock out"} ${slot_rows[0].user_id} - ${day_names[floor((av) / 5)]} ${capitalize(meal_names[(av) % 5])} ${person_rows[0].first_name}"
                    }
                }
                set {
                    name = "photo_ids"
                    value = []
                }
                if {
                    when = null != null
                    call {
                        name = "asset.create_list_file"
                        into = "file"
                        bytes = null
                    }
                    call {
                        name = "chat.list_post"
                        into = "post_rows"
                        id = a
                        ops = ["id_eq"]
                    }
                    for {
                        over = [post_rows[0].user_id]
                        as = "owner"
                        if {
                            when = owner != me
                            call {
                                name = "user.list_id"
                                into = "owner_rows"
                                id = owner
                                ops = ["id_eq"]
                            }
                            if {
                                when = owner_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                call {
                                    name = "graph.create_list_link"
                                    a_id = file[0].id
                                    b_id = owner
                                    link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                }
                            }
                        }
                        call {
                            name = "graph.list_link"
                            into = "post_recipients"
                            a_id = a
                            link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                            ops = ["a_id_eq", "link_type_eq"]
                        }
                        for {
                            over = post_recipients
                            as = "rl"
                            if {
                                when = rl.b_id != me && rl.b_id != owner
                                call {
                                    name = "user.list_id"
                                    into = "reader_rows"
                                    id = rl.b_id
                                    ops = ["id_eq"]
                                }
                                if {
                                    when = reader_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                    call {
                                        name = "graph.create_list_link"
                                        a_id = file[0].id
                                        b_id = rl.b_id
                                        link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                    }
                                }
                            }
                        }
                    }
                    set {
                        name = "photo_ids"
                        value = [file[0].id]
                    }
                }
                if {
                    when = name != "" || "" != "" || size(photo_ids) > 0
                    set {
                        name = "parts"
                        value = [replace(replace(name, chr(31), ""), chr(30), "")]
                    }
                    for {
                        over = photo_ids
                        as = "p"
                        set {
                            name = "parts"
                            value = append(parts, "${p}")
                        }
                    }
                    for {
                        over = range(0, 10 - size(photo_ids))
                        as = "z"
                        set {
                            name = "parts"
                            value = append(parts, "0")
                        }
                    }
                    set {
                        name = "parts"
                        value = append(parts, "")
                    }
                    set {
                        name = "parts"
                        value = append(parts, "${0}")
                    }
                    call {
                        name = "chat.reply"
                        into = "answer"
                        post_id = a
                        link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
                        bytes = join(parts, chr(31)) + chr(30)
                    }
                    if {
                        when = name != ""
                        set {
                            name = "draft"
                            value = ""
                        }
                        set {
                            name = "reply_to"
                            value = null
                        }
                    }
                    for {
                        over = [split(ends_with(answer, chr(30)) ? substr(answer, 0, len(answer) - 1) : answer, chr(31))]
                        as = "fields"
                        for {
                            over = [number(fields[13])]
                            as = "quoted"
                            for {
                                over = [quoted == 0 ? -1 : find(messages, "time", quoted)]
                                as = "target"
                                if {
                                    when = fields[12] != ""
                                    set {
                                        name = "reactions"
                                        value = put(reactions, "${target}", fields[12])
                                    }
                                    else {
                                        if {
                                            when = quoted != 0
                                            set {
                                                name = "quotes"
                                                value = put(quotes, "${size(messages)}", target)
                                            }
                                        }
                                        set {
                                            name = "attached"
                                            value = []
                                        }
                                        for {
                                            over = range(2, 12)
                                            as = "f"
                                            if {
                                                when = number(fields[f]) != 0
                                                set {
                                                    name = "attached"
                                                    value = append(attached, number(fields[f]))
                                                }
                                            }
                                        }
                                        if {
                                            when = size(attached) > 0
                                            set {
                                                name = "photos"
                                                value = put(photos, "${size(messages)}", attached)
                                            }
                                        }
                                        if {
                                            when = size(messages) == 0
                                            set {
                                                name = "title"
                                                value = fields[1]
                                            }
                                        }
                                        set {
                                            name = "messages"
                                            value = append(messages, { time = number(fields[0]), sender = me, text = fields[1] })
                                        }
                                    }
                                }
                            }
                        }
                    }
                    set {
                        name = "runs"
                        value = []
                    }
                    for {
                        over = range(0, size(messages))
                        as = "i"
                        if {
                            when = i == 0 || messages[i - 1].sender != messages[i].sender
                            set {
                                name = "runs"
                                value = append(runs, i)
                            }
                        }
                    }
                }
                if {
                    when = clock_in_shift != 0 || clock_out_shift != 0
                    set {
                        name = "messages"
                        value = append(messages, { time = last(messages).time, sender = bot_id, text = "" })
                    }
                    set {
                        name = "runs"
                        value = []
                    }
                    for {
                        over = range(0, size(messages))
                        as = "i"
                        if {
                            when = i == 0 || messages[i - 1].sender != messages[i].sender
                            set {
                                name = "runs"
                                value = append(runs, i)
                            }
                        }
                    }
                    set {
                        name = "answering"
                        value = true
                    }
                    if {
                        when = clock_in_shift != 0
                        call {
                            name = "care.ai_clock_in"
                            post_id = a
                            shift_id = clock_in_shift
                            lat = 0
                            lon = 0
                            photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                        }
                    }
                    if {
                        when = clock_out_shift != 0
                        call {
                            name = "care.ai_clock_out"
                            post_id = a
                            shift_id = clock_out_shift
                            lat = 0
                            lon = 0
                            photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                        }
                    }
                    set {
                        name = "reload"
                        value = reload + 1
                    }
                }
            }
        }
        set {
            name = "answering"
            value = false
        }
    }
    column {
        fill_max_size = true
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
                for {
                    over = range(0, size(runs))
                    as = "run"
                    for {
                        over = [runs[run]]
                        as = "start"
                        for {
                            over = [run == size(runs) - 1 ? size(messages) : runs[run + 1]]
                            as = "end"
                            for {
                                over = [messages[start].sender]
                                as = "sender"
                                for {
                                    over = [sender == me]
                                    as = "mine"
                                    column {
                                        key = "${start}"
                                        animate_item = true
                                        fill_max_width = true
                                        if {
                                            when = run == 0 || day(messages[start - 1].time) != day(messages[start].time)
                                            box {
                                                fill_max_width = true
                                                padding_top = 12
                                                content_align = "center"
                                                surface {
                                                    shape = "circle"
                                                    color = "surface_container_high"
                                                    text {
                                                        value = day(messages[start].time)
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
                                            padding_top = 14
                                            if {
                                                when = !mine
                                                box {
                                                    match_parent_size = true
                                                    column {
                                                        width = 40
                                                        fill_max_height = true
                                                        shape = "rounded:20"
                                                        background = "${tones[(sender) % 3]}@0.35"
                                                        box {
                                                            size = 40
                                                            shape = chat_shapes[(sender) % 8]
                                                            background = tones[(sender) % 3]
                                                            content_align = "center"
                                                            text {
                                                                value = initials(has(names, "${sender}") ? get(names, "${sender}") : title)
                                                                style = "label_large"
                                                                color = on_tones[(sender) % 3]
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            column {
                                                fill_max_width = true
                                                padding_start = mine ? 0 : 50
                                                align = mine ? "end" : "start"
                                                spaced_by = 2
                                                if {
                                                    when = !mine
                                                    text {
                                                        value = has(names, "${sender}") ? get(names, "${sender}") : title
                                                        style = "label_medium"
                                                        color = "on_surface_variant"
                                                        padding_start = 4
                                                        padding_top = 2
                                                    }
                                                }
                                                for {
                                                    over = range(start, end)
                                                    as = "position"
                                                    animated_visibility {
                                                        visible = true
                                                        appear = position >= seeded
                                                        enter = "pop"
                                                        column {
                                                            align = mine ? "end" : "start"
                                                            box {
                                                                surface {
                                                                    shape = mine ? "corners:20,${position == start ? 20 : 6},${position == end - 1 ? 20 : 6},20" : "corners:${position == start ? 20 : 6},20,20,${position == end - 1 ? 20 : 6}"
                                                                    color = mine ? "primary" : "surface_container_high"
                                                                    content_color = mine ? "on_primary" : "on_surface"
                                                                    width_in_max = 320
                                                                    on_click {
                                                                    }
                                                                    on_long_press {
                                                                        set {
                                                                            name = "menu_at"
                                                                            value = position
                                                                        }
                                                                    }
                                                                    column {
                                                                        padding_horizontal = 14
                                                                        padding_vertical = 10
                                                                        spaced_by = 6
                                                                        if {
                                                                            when = has(quotes, "${position}")
                                                                            surface {
                                                                                shape = "small"
                                                                                color = "content@0.12"
                                                                                column {
                                                                                    padding_horizontal = 10
                                                                                    padding_vertical = 6
                                                                                    text {
                                                                                        value = messages[get(quotes, "${position}")].sender == me ? "You" : title
                                                                                        style = "label_medium"
                                                                                    }
                                                                                    text {
                                                                                        value = messages[get(quotes, "${position}")].text
                                                                                        style = "body_small"
                                                                                        max_lines = 2
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        if {
                                                                            when = has(photos, "${position}")
                                                                            for {
                                                                                over = get(photos, "${position}")
                                                                                as = "photo"
                                                                                if {
                                                                                    when = has(mimes, "${photo}")
                                                                                    image {
                                                                                        url = "${api_url()}/care/${photo}.${get(mimes, "${photo}") == ASSET_LIST_FILE_MIME_IMAGE_PNG ? "png" : get(mimes, "${photo}") == ASSET_LIST_FILE_MIME_IMAGE_JPG ? "jpg" : ""}"
                                                                                        width_in_max = 280
                                                                                        shape = "medium"
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        if {
                                                                            when = answering && position == size(messages) - 1
                                                                            row {
                                                                                padding_vertical = 6
                                                                                spaced_by = 6
                                                                                for {
                                                                                    over = range(0, 3)
                                                                                    as = "dot"
                                                                                    box {
                                                                                        size = 8
                                                                                        pulse = dot
                                                                                        shape = "circle"
                                                                                        background = "on_surface_variant"
                                                                                    }
                                                                                }
                                                                            }
                                                                            else {
                                                                                if {
                                                                                    when = messages[position].text != ""
                                                                                    text {
                                                                                        value = messages[position].text
                                                                                        style = "body_large"
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                menu {
                                                                    expanded = menu_at == position
                                                                    on_dismiss {
                                                                        set {
                                                                            name = "menu_at"
                                                                            value = null
                                                                        }
                                                                    }
                                                                    row {
                                                                        padding_horizontal = 8
                                                                        for {
                                                                            over = ["👍", "❤️", "🙏", "✅"]
                                                                            as = "emoji"
                                                                            text_button {
                                                                                label = emoji
                                                                                on_click {
                                                                                    set {
                                                                                        name = "menu_at"
                                                                                        value = null
                                                                                    }
                                                                                    set {
                                                                                        name = "photo_ids"
                                                                                        value = []
                                                                                    }
                                                                                    if {
                                                                                        when = null != null
                                                                                        call {
                                                                                            name = "asset.create_list_file"
                                                                                            into = "file"
                                                                                            bytes = null
                                                                                        }
                                                                                        call {
                                                                                            name = "chat.list_post"
                                                                                            into = "post_rows"
                                                                                            id = a
                                                                                            ops = ["id_eq"]
                                                                                        }
                                                                                        for {
                                                                                            over = [post_rows[0].user_id]
                                                                                            as = "owner"
                                                                                            if {
                                                                                                when = owner != me
                                                                                                call {
                                                                                                    name = "user.list_id"
                                                                                                    into = "owner_rows"
                                                                                                    id = owner
                                                                                                    ops = ["id_eq"]
                                                                                                }
                                                                                                if {
                                                                                                    when = owner_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                                                                                    call {
                                                                                                        name = "graph.create_list_link"
                                                                                                        a_id = file[0].id
                                                                                                        b_id = owner
                                                                                                        link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            call {
                                                                                                name = "graph.list_link"
                                                                                                into = "post_recipients"
                                                                                                a_id = a
                                                                                                link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                                                                                                ops = ["a_id_eq", "link_type_eq"]
                                                                                            }
                                                                                            for {
                                                                                                over = post_recipients
                                                                                                as = "rl"
                                                                                                if {
                                                                                                    when = rl.b_id != me && rl.b_id != owner
                                                                                                    call {
                                                                                                        name = "user.list_id"
                                                                                                        into = "reader_rows"
                                                                                                        id = rl.b_id
                                                                                                        ops = ["id_eq"]
                                                                                                    }
                                                                                                    if {
                                                                                                        when = reader_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                                                                                        call {
                                                                                                            name = "graph.create_list_link"
                                                                                                            a_id = file[0].id
                                                                                                            b_id = rl.b_id
                                                                                                            link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        set {
                                                                                            name = "photo_ids"
                                                                                            value = [file[0].id]
                                                                                        }
                                                                                    }
                                                                                    if {
                                                                                        when = "" != "" || emoji != "" || size(photo_ids) > 0
                                                                                        set {
                                                                                            name = "parts"
                                                                                            value = [replace(replace("", chr(31), ""), chr(30), "")]
                                                                                        }
                                                                                        for {
                                                                                            over = photo_ids
                                                                                            as = "p"
                                                                                            set {
                                                                                                name = "parts"
                                                                                                value = append(parts, "${p}")
                                                                                            }
                                                                                        }
                                                                                        for {
                                                                                            over = range(0, 10 - size(photo_ids))
                                                                                            as = "z"
                                                                                            set {
                                                                                                name = "parts"
                                                                                                value = append(parts, "0")
                                                                                            }
                                                                                        }
                                                                                        set {
                                                                                            name = "parts"
                                                                                            value = append(parts, emoji)
                                                                                        }
                                                                                        set {
                                                                                            name = "parts"
                                                                                            value = append(parts, "${messages[position].time}")
                                                                                        }
                                                                                        call {
                                                                                            name = "chat.reply"
                                                                                            into = "answer"
                                                                                            post_id = a
                                                                                            link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
                                                                                            bytes = join(parts, chr(31)) + chr(30)
                                                                                        }
                                                                                        if {
                                                                                            when = "" != ""
                                                                                            set {
                                                                                                name = "draft"
                                                                                                value = ""
                                                                                            }
                                                                                            set {
                                                                                                name = "reply_to"
                                                                                                value = null
                                                                                            }
                                                                                        }
                                                                                        for {
                                                                                            over = [split(ends_with(answer, chr(30)) ? substr(answer, 0, len(answer) - 1) : answer, chr(31))]
                                                                                            as = "fields"
                                                                                            for {
                                                                                                over = [number(fields[13])]
                                                                                                as = "quoted"
                                                                                                for {
                                                                                                    over = [quoted == 0 ? -1 : find(messages, "time", quoted)]
                                                                                                    as = "target"
                                                                                                    if {
                                                                                                        when = fields[12] != ""
                                                                                                        set {
                                                                                                            name = "reactions"
                                                                                                            value = put(reactions, "${target}", fields[12])
                                                                                                        }
                                                                                                        else {
                                                                                                            if {
                                                                                                                when = quoted != 0
                                                                                                                set {
                                                                                                                    name = "quotes"
                                                                                                                    value = put(quotes, "${size(messages)}", target)
                                                                                                                }
                                                                                                            }
                                                                                                            set {
                                                                                                                name = "attached"
                                                                                                                value = []
                                                                                                            }
                                                                                                            for {
                                                                                                                over = range(2, 12)
                                                                                                                as = "f"
                                                                                                                if {
                                                                                                                    when = number(fields[f]) != 0
                                                                                                                    set {
                                                                                                                        name = "attached"
                                                                                                                        value = append(attached, number(fields[f]))
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            if {
                                                                                                                when = size(attached) > 0
                                                                                                                set {
                                                                                                                    name = "photos"
                                                                                                                    value = put(photos, "${size(messages)}", attached)
                                                                                                                }
                                                                                                            }
                                                                                                            if {
                                                                                                                when = size(messages) == 0
                                                                                                                set {
                                                                                                                    name = "title"
                                                                                                                    value = fields[1]
                                                                                                                }
                                                                                                            }
                                                                                                            set {
                                                                                                                name = "messages"
                                                                                                                value = append(messages, { time = number(fields[0]), sender = me, text = fields[1] })
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        set {
                                                                                            name = "runs"
                                                                                            value = []
                                                                                        }
                                                                                        for {
                                                                                            over = range(0, size(messages))
                                                                                            as = "i"
                                                                                            if {
                                                                                                when = i == 0 || messages[i - 1].sender != messages[i].sender
                                                                                                set {
                                                                                                    name = "runs"
                                                                                                    value = append(runs, i)
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    if {
                                                                                        when = clock_in_shift != 0 || clock_out_shift != 0
                                                                                        set {
                                                                                            name = "messages"
                                                                                            value = append(messages, { time = last(messages).time, sender = bot_id, text = "" })
                                                                                        }
                                                                                        set {
                                                                                            name = "runs"
                                                                                            value = []
                                                                                        }
                                                                                        for {
                                                                                            over = range(0, size(messages))
                                                                                            as = "i"
                                                                                            if {
                                                                                                when = i == 0 || messages[i - 1].sender != messages[i].sender
                                                                                                set {
                                                                                                    name = "runs"
                                                                                                    value = append(runs, i)
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        set {
                                                                                            name = "answering"
                                                                                            value = true
                                                                                        }
                                                                                        if {
                                                                                            when = clock_in_shift != 0
                                                                                            call {
                                                                                                name = "care.ai_clock_in"
                                                                                                post_id = a
                                                                                                shift_id = clock_in_shift
                                                                                                lat = 0
                                                                                                lon = 0
                                                                                                photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                                                                            }
                                                                                        }
                                                                                        if {
                                                                                            when = clock_out_shift != 0
                                                                                            call {
                                                                                                name = "care.ai_clock_out"
                                                                                                post_id = a
                                                                                                shift_id = clock_out_shift
                                                                                                lat = 0
                                                                                                lon = 0
                                                                                                photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                                                                            }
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
                                                                    item {
                                                                        label = "Reply"
                                                                        icon = "Reply"
                                                                        on_click {
                                                                            set {
                                                                                name = "reply_to"
                                                                                value = position
                                                                            }
                                                                            set {
                                                                                name = "menu_at"
                                                                                value = null
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            if {
                                                                when = has(reactions, "${position}")
                                                                surface {
                                                                    shape = "circle"
                                                                    color = "surface_container_highest"
                                                                    shadow = 1
                                                                    offset_y = -8
                                                                    padding_horizontal = 10
                                                                    text {
                                                                        value = get(reactions, "${position}")
                                                                        padding_horizontal = 8
                                                                        padding_vertical = 2
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                text {
                                                    value = mine && end == size(messages) ? "${clock(messages[end - 1].time)} · Delivered" : clock(messages[end - 1].time)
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
            }
            animated_visibility {
                visible = can_scroll_forward("messages")
                enter = "scale"
                align = "bottom_end"
                padding = 16
                extended_fab {
                    icon = "ArrowDownward"
                    label = fresh > 0 ? "${fresh} new" : "Latest"
                    on_click {
                        set {
                            name = "follow"
                            value = true
                        }
                        set {
                            name = "fresh"
                            value = 0
                        }
                        scroll_to {
                            list = "messages"
                            index = size(runs) + 1
                        }
                    }
                }
            }
            effect {
                keys = [size(messages)]
                if {
                    when = follow
                    scroll_to {
                        list = "messages"
                        index = size(runs) + 1
                    }
                }
            }
            effect {
                keys = [can_scroll_forward("messages")]
                if {
                    when = !can_scroll_forward("messages")
                    set {
                        name = "fresh"
                        value = 0
                    }
                }
            }
            effect {
                keys = [visible_keys("messages")]
                if {
                    when = shown
                    set {
                        name = "top"
                        value = -1
                    }
                    for {
                        over = visible_keys("messages")
                        as = "k"
                        if {
                            when = number(k) != null && number(k) < size(messages) && number(k) > top
                            set {
                                name = "top"
                                value = number(k)
                            }
                        }
                    }
                    if {
                        when = top != -1
                        set {
                            name = "next"
                            value = -1
                        }
                        for {
                            over = runs
                            as = "r"
                            if {
                                when = r > top && next == -1
                                set {
                                    name = "next"
                                    value = r
                                }
                            }
                        }
                        for {
                            over = [(next == -1 ? size(messages) : next) - 1]
                            as = "p"
                            if {
                                when = messages[p].time > read_to
                                call {
                                    name = "chat.list_read"
                                    into = "mine_reads"
                                    user_id = me
                                    post_id = a
                                    ops = ["user_id_eq", "post_id_eq"]
                                }
                                if {
                                    when = size(mine_reads) == 0
                                    call {
                                        name = "chat.create_list_read"
                                        user_id = me
                                        post_id = a
                                        timestamp = messages[p].time
                                    }
                                    else {
                                        call {
                                            name = "chat.patch_list_read_timestamp"
                                            id = mine_reads[0].id
                                            timestamp = messages[p].time
                                        }
                                    }
                                }
                                set {
                                    name = "read_to"
                                    value = messages[p].time
                                }
                            }
                        }
                    }
                }
            }
        }
        surface {
            color = "surface_container"
            fill_max_width = true
            column {
                fill_max_width = true
                nav_bars_padding = true
                ime_padding = true
                wrap_content_width = "center"
                width_in_max = "expanded"
                padding_horizontal = 12
                padding_vertical = 8
                spaced_by = 8
                animated_visibility {
                    visible = reply_to != null
                    enter = "expand"
                    if {
                        when = reply_to != null
                        surface {
                            shape = "large"
                            color = "surface_container_highest"
                            row {
                                padding_start = 16
                                align = "center"
                                column {
                                    weight = 1
                                    padding_vertical = 10
                                    text {
                                        value = messages[reply_to].sender == me ? "Replying to yourself" : "Replying to ${title}"
                                        style = "label_medium"
                                        color = "primary"
                                    }
                                    text {
                                        value = messages[reply_to].text
                                        style = "body_small"
                                        max_lines = 1
                                    }
                                }
                                icon_button {
                                    icon = "Close"
                                    description = "Cancel reply"
                                    on_click {
                                        set {
                                            name = "reply_to"
                                            value = null
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                row {
                    align = "center"
                    spaced_by = 4
                    icon_button {
                        icon = "AddPhotoAlternate"
                        description = "Add a photo"
                        on_click {
                            set {
                                name = "sheet"
                                value = true
                            }
                        }
                    }
                    text_field {
                        value = draft
                        filled = true
                        placeholder = "Message"
                        max_lines = 5
                        shape = "extra_large"
                        no_indicator = true
                        weight = 1
                        on_change {
                            set {
                                name = "draft"
                                value = it
                            }
                        }
                    }
                    icon_button {
                        icon = "Send"
                        description = "Send"
                        filled = true
                        enabled = !sending && !blank(draft)
                        on_click {
                            busy = "sending"
                            set {
                                name = "photo_ids"
                                value = []
                            }
                            if {
                                when = null != null
                                call {
                                    name = "asset.create_list_file"
                                    into = "file"
                                    bytes = null
                                }
                                call {
                                    name = "chat.list_post"
                                    into = "post_rows"
                                    id = a
                                    ops = ["id_eq"]
                                }
                                for {
                                    over = [post_rows[0].user_id]
                                    as = "owner"
                                    if {
                                        when = owner != me
                                        call {
                                            name = "user.list_id"
                                            into = "owner_rows"
                                            id = owner
                                            ops = ["id_eq"]
                                        }
                                        if {
                                            when = owner_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                            call {
                                                name = "graph.create_list_link"
                                                a_id = file[0].id
                                                b_id = owner
                                                link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                            }
                                        }
                                    }
                                    call {
                                        name = "graph.list_link"
                                        into = "post_recipients"
                                        a_id = a
                                        link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                                        ops = ["a_id_eq", "link_type_eq"]
                                    }
                                    for {
                                        over = post_recipients
                                        as = "rl"
                                        if {
                                            when = rl.b_id != me && rl.b_id != owner
                                            call {
                                                name = "user.list_id"
                                                into = "reader_rows"
                                                id = rl.b_id
                                                ops = ["id_eq"]
                                            }
                                            if {
                                                when = reader_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                                call {
                                                    name = "graph.create_list_link"
                                                    a_id = file[0].id
                                                    b_id = rl.b_id
                                                    link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                                }
                                            }
                                        }
                                    }
                                }
                                set {
                                    name = "photo_ids"
                                    value = [file[0].id]
                                }
                            }
                            if {
                                when = trim(draft) != "" || "" != "" || size(photo_ids) > 0
                                set {
                                    name = "parts"
                                    value = [replace(replace(trim(draft), chr(31), ""), chr(30), "")]
                                }
                                for {
                                    over = photo_ids
                                    as = "p"
                                    set {
                                        name = "parts"
                                        value = append(parts, "${p}")
                                    }
                                }
                                for {
                                    over = range(0, 10 - size(photo_ids))
                                    as = "z"
                                    set {
                                        name = "parts"
                                        value = append(parts, "0")
                                    }
                                }
                                set {
                                    name = "parts"
                                    value = append(parts, "")
                                }
                                set {
                                    name = "parts"
                                    value = append(parts, "${reply_to == null ? 0 : messages[reply_to].time}")
                                }
                                call {
                                    name = "chat.reply"
                                    into = "answer"
                                    post_id = a
                                    link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
                                    bytes = join(parts, chr(31)) + chr(30)
                                }
                                if {
                                    when = trim(draft) != ""
                                    set {
                                        name = "draft"
                                        value = ""
                                    }
                                    set {
                                        name = "reply_to"
                                        value = null
                                    }
                                }
                                for {
                                    over = [split(ends_with(answer, chr(30)) ? substr(answer, 0, len(answer) - 1) : answer, chr(31))]
                                    as = "fields"
                                    for {
                                        over = [number(fields[13])]
                                        as = "quoted"
                                        for {
                                            over = [quoted == 0 ? -1 : find(messages, "time", quoted)]
                                            as = "target"
                                            if {
                                                when = fields[12] != ""
                                                set {
                                                    name = "reactions"
                                                    value = put(reactions, "${target}", fields[12])
                                                }
                                                else {
                                                    if {
                                                        when = quoted != 0
                                                        set {
                                                            name = "quotes"
                                                            value = put(quotes, "${size(messages)}", target)
                                                        }
                                                    }
                                                    set {
                                                        name = "attached"
                                                        value = []
                                                    }
                                                    for {
                                                        over = range(2, 12)
                                                        as = "f"
                                                        if {
                                                            when = number(fields[f]) != 0
                                                            set {
                                                                name = "attached"
                                                                value = append(attached, number(fields[f]))
                                                            }
                                                        }
                                                    }
                                                    if {
                                                        when = size(attached) > 0
                                                        set {
                                                            name = "photos"
                                                            value = put(photos, "${size(messages)}", attached)
                                                        }
                                                    }
                                                    if {
                                                        when = size(messages) == 0
                                                        set {
                                                            name = "title"
                                                            value = fields[1]
                                                        }
                                                    }
                                                    set {
                                                        name = "messages"
                                                        value = append(messages, { time = number(fields[0]), sender = me, text = fields[1] })
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                set {
                                    name = "runs"
                                    value = []
                                }
                                for {
                                    over = range(0, size(messages))
                                    as = "i"
                                    if {
                                        when = i == 0 || messages[i - 1].sender != messages[i].sender
                                        set {
                                            name = "runs"
                                            value = append(runs, i)
                                        }
                                    }
                                }
                            }
                            if {
                                when = clock_in_shift != 0 || clock_out_shift != 0
                                set {
                                    name = "messages"
                                    value = append(messages, { time = last(messages).time, sender = bot_id, text = "" })
                                }
                                set {
                                    name = "runs"
                                    value = []
                                }
                                for {
                                    over = range(0, size(messages))
                                    as = "i"
                                    if {
                                        when = i == 0 || messages[i - 1].sender != messages[i].sender
                                        set {
                                            name = "runs"
                                            value = append(runs, i)
                                        }
                                    }
                                }
                                set {
                                    name = "answering"
                                    value = true
                                }
                                if {
                                    when = clock_in_shift != 0
                                    call {
                                        name = "care.ai_clock_in"
                                        post_id = a
                                        shift_id = clock_in_shift
                                        lat = 0
                                        lon = 0
                                        photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                    }
                                }
                                if {
                                    when = clock_out_shift != 0
                                    call {
                                        name = "care.ai_clock_out"
                                        post_id = a
                                        shift_id = clock_out_shift
                                        lat = 0
                                        lon = 0
                                        photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                    }
                                }
                                set {
                                    name = "reload"
                                    value = reload + 1
                                }
                            }
                            set {
                                name = "follow"
                                value = true
                            }
                        }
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
        for {
            over = [{ label = "Photo library", icon = "PhotoLibrary" }, { label = "Camera", icon = "PhotoCamera" }, { label = "Location", icon = "LocationOn" }, { label = "Document", icon = "Description" }]
            as = "choice"
            list_item {
                headline = choice.label
                color = "transparent"
                leading {
                    icon {
                        name = choice.icon
                    }
                }
                on_click {
                    busy = "sending"
                    set {
                        name = "sheet"
                        value = false
                    }
                    if {
                        when = choice.icon == "PhotoLibrary"
                        pick_file {
                            type = "image"
                            into = "picked"
                        }
                        if {
                            when = picked != null
                            set {
                                name = "follow"
                                value = true
                            }
                            set {
                                name = "photo_ids"
                                value = []
                            }
                            if {
                                when = picked != null
                                call {
                                    name = "asset.create_list_file"
                                    into = "file"
                                    bytes = picked
                                }
                                call {
                                    name = "chat.list_post"
                                    into = "post_rows"
                                    id = a
                                    ops = ["id_eq"]
                                }
                                for {
                                    over = [post_rows[0].user_id]
                                    as = "owner"
                                    if {
                                        when = owner != me
                                        call {
                                            name = "user.list_id"
                                            into = "owner_rows"
                                            id = owner
                                            ops = ["id_eq"]
                                        }
                                        if {
                                            when = owner_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                            call {
                                                name = "graph.create_list_link"
                                                a_id = file[0].id
                                                b_id = owner
                                                link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                            }
                                        }
                                    }
                                    call {
                                        name = "graph.list_link"
                                        into = "post_recipients"
                                        a_id = a
                                        link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                                        ops = ["a_id_eq", "link_type_eq"]
                                    }
                                    for {
                                        over = post_recipients
                                        as = "rl"
                                        if {
                                            when = rl.b_id != me && rl.b_id != owner
                                            call {
                                                name = "user.list_id"
                                                into = "reader_rows"
                                                id = rl.b_id
                                                ops = ["id_eq"]
                                            }
                                            if {
                                                when = reader_rows[0].user_type != USER_LIST_ID_USER_TYPE_BOT
                                                call {
                                                    name = "graph.create_list_link"
                                                    a_id = file[0].id
                                                    b_id = rl.b_id
                                                    link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
                                                }
                                            }
                                        }
                                    }
                                }
                                set {
                                    name = "photo_ids"
                                    value = [file[0].id]
                                }
                            }
                            if {
                                when = "" != "" || "" != "" || size(photo_ids) > 0
                                set {
                                    name = "parts"
                                    value = [replace(replace("", chr(31), ""), chr(30), "")]
                                }
                                for {
                                    over = photo_ids
                                    as = "p"
                                    set {
                                        name = "parts"
                                        value = append(parts, "${p}")
                                    }
                                }
                                for {
                                    over = range(0, 10 - size(photo_ids))
                                    as = "z"
                                    set {
                                        name = "parts"
                                        value = append(parts, "0")
                                    }
                                }
                                set {
                                    name = "parts"
                                    value = append(parts, "")
                                }
                                set {
                                    name = "parts"
                                    value = append(parts, "${0}")
                                }
                                call {
                                    name = "chat.reply"
                                    into = "answer"
                                    post_id = a
                                    link_type = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
                                    bytes = join(parts, chr(31)) + chr(30)
                                }
                                if {
                                    when = "" != ""
                                    set {
                                        name = "draft"
                                        value = ""
                                    }
                                    set {
                                        name = "reply_to"
                                        value = null
                                    }
                                }
                                for {
                                    over = [split(ends_with(answer, chr(30)) ? substr(answer, 0, len(answer) - 1) : answer, chr(31))]
                                    as = "fields"
                                    for {
                                        over = [number(fields[13])]
                                        as = "quoted"
                                        for {
                                            over = [quoted == 0 ? -1 : find(messages, "time", quoted)]
                                            as = "target"
                                            if {
                                                when = fields[12] != ""
                                                set {
                                                    name = "reactions"
                                                    value = put(reactions, "${target}", fields[12])
                                                }
                                                else {
                                                    if {
                                                        when = quoted != 0
                                                        set {
                                                            name = "quotes"
                                                            value = put(quotes, "${size(messages)}", target)
                                                        }
                                                    }
                                                    set {
                                                        name = "attached"
                                                        value = []
                                                    }
                                                    for {
                                                        over = range(2, 12)
                                                        as = "f"
                                                        if {
                                                            when = number(fields[f]) != 0
                                                            set {
                                                                name = "attached"
                                                                value = append(attached, number(fields[f]))
                                                            }
                                                        }
                                                    }
                                                    if {
                                                        when = size(attached) > 0
                                                        set {
                                                            name = "photos"
                                                            value = put(photos, "${size(messages)}", attached)
                                                        }
                                                    }
                                                    if {
                                                        when = size(messages) == 0
                                                        set {
                                                            name = "title"
                                                            value = fields[1]
                                                        }
                                                    }
                                                    set {
                                                        name = "messages"
                                                        value = append(messages, { time = number(fields[0]), sender = me, text = fields[1] })
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                set {
                                    name = "runs"
                                    value = []
                                }
                                for {
                                    over = range(0, size(messages))
                                    as = "i"
                                    if {
                                        when = i == 0 || messages[i - 1].sender != messages[i].sender
                                        set {
                                            name = "runs"
                                            value = append(runs, i)
                                        }
                                    }
                                }
                            }
                            if {
                                when = clock_in_shift != 0 || clock_out_shift != 0
                                set {
                                    name = "messages"
                                    value = append(messages, { time = last(messages).time, sender = bot_id, text = "" })
                                }
                                set {
                                    name = "runs"
                                    value = []
                                }
                                for {
                                    over = range(0, size(messages))
                                    as = "i"
                                    if {
                                        when = i == 0 || messages[i - 1].sender != messages[i].sender
                                        set {
                                            name = "runs"
                                            value = append(runs, i)
                                        }
                                    }
                                }
                                set {
                                    name = "answering"
                                    value = true
                                }
                                if {
                                    when = clock_in_shift != 0
                                    call {
                                        name = "care.ai_clock_in"
                                        post_id = a
                                        shift_id = clock_in_shift
                                        lat = 0
                                        lon = 0
                                        photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                    }
                                }
                                if {
                                    when = clock_out_shift != 0
                                    call {
                                        name = "care.ai_clock_out"
                                        post_id = a
                                        shift_id = clock_out_shift
                                        lat = 0
                                        lon = 0
                                        photo_asset_id = size(photo_ids) == 0 ? 0 : photo_ids[0]
                                    }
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
        }
        spacer {
            height = 24
        }
    }
}
