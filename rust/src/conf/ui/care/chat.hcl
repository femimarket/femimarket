screen "care_chat_post" {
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
    arg "b" {
    }
    state "posts" {
        value = []
    }
    state "comments" {
        value = {}
    }
    state "reads" {
        value = []
    }
    state "pins" {
        value = []
    }
    state "loading" {
        value = true
    }
    state "reload" {
        value = 0
    }
    state "derive" {
        value = 0
    }
    state "unread_only" {
        value = false
    }
    state "clocking" {
        value = false
    }
    state "query" {
        value = ""
    }
    state "wide" {
        value = false
    }
    state "searched" {
        value = false
    }
    state "linked" {
        value = []
    }
    state "choosing" {
        value = false
    }
    state "post_id" {
        value = 0
    }
    state "recipients" {
        value = []
    }
    state "recipient" {
        value = 0
    }
    state "shown" {
        value = []
    }
    state "sections" {
        value = []
    }
    state "unread_total" {
        value = 0
    }
    state "name" {
        value = ""
    }
    state "started" {
        value = []
        local = true
        key = "ui.care_chat.started"
    }
    state "replied" {
        value = []
        local = true
        key = "ui.care_chat.replied"
    }
    state "time" {
        value = "any"
        local = true
        key = "ui.care_chat.time"
    }
    state "time_names" {
        value = { any = "Time", last_hour = "Last hour", today = "Today", this_week = "This week", older = "Older" }
    }
    state "filtered" {
        value = []
    }
    state "filtering" {
        value = false
    }
    effect {
        keys = [started, replied, time]
        busy = "filtering"
        if {
            when = size(started) > 0 || size(replied) > 0 || time != "any"
            set {
                name = "started_text"
                value = "started_by"
            }
            for {
                over = started
                as = "p"
                set {
                    name = "started_text"
                    value = "${started_text}${chr(31)}${p.id}"
                }
            }
            set {
                name = "replied_text"
                value = "replied_by"
            }
            for {
                over = replied
                as = "p"
                set {
                    name = "replied_text"
                    value = "${replied_text}${chr(31)}${p.id}"
                }
            }
            call {
                name = "chat.list_post_filter"
                into = "answer"
                bytes = "${started_text}${chr(30)}${replied_text}${chr(30)}time${chr(31)}${time}${chr(30)}"
            }
            set {
                name = "filtered"
                value = split(answer, ",")
            }
            else {
                set {
                    name = "filtered"
                    value = []
                }
            }
        }
    }
    effect {
        keys = [reload]
        busy = "loading"
        call {
            name = "chat.list_post"
            into = "posts"
        }
        set {
            name = "comments"
            value = {}
        }
        for {
            over = posts
            as = "post"
            set {
                name = "list"
                value = []
            }
            call {
                name = "chat.list_reply"
                into = "replies"
                post_id = post.id
                ops = ["post_id_eq"]
            }
            for {
                over = replies
                as = "reply"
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
                            name = "list"
                            value = append(list, { sender = reply.user_id, time = number(first(split(comment, chr(31)))), fields = split(comment, chr(31)) })
                        }
                    }
                }
            }
            set {
                name = "list"
                value = sort_by(list, "time")
            }
            set {
                name = "comments"
                value = put(comments, "${post.id}", list)
            }
        }
        call {
            name = "chat.list_read"
            into = "reads"
            user_id = me
            ops = ["user_id_eq"]
        }
        call {
            name = "chat.pin"
            into = "pins"
            user_id = me
            ops = ["user_id_eq"]
        }
        set {
            name = "derive"
            value = derive + 1
        }
    }
    effect {
        keys = [derive, query, unread_only, searched, filtered]
        set {
            name = "shown"
            value = []
        }
        for {
            over = posts
            as = "post"
            if {
                when = has(comments, "${post.id}")
                for {
                    over = [get(comments, "${post.id}")]
                    as = "cs"
                    set {
                        name = "last_time"
                        value = size(cs) == 0 ? 0 : last(cs).time
                    }
                    set {
                        name = "read_at"
                        value = 0
                    }
                    for {
                        over = reads
                        as = "r"
                        if {
                            when = r.post_id == post.id
                            set {
                                name = "read_at"
                                value = r.timestamp
                            }
                        }
                    }
                    set {
                        name = "unread"
                        value = 0
                    }
                    for {
                        over = cs
                        as = "c"
                        if {
                            when = c.sender != me && c.time > read_at
                            set {
                                name = "unread"
                                value = unread + 1
                            }
                        }
                    }
                    set {
                        name = "title"
                        value = size(cs) == 0 ? "" : first(cs).fields[1]
                    }
                    set {
                        name = "last_text"
                        value = size(cs) == 0 ? "" : last(cs).fields[12] != "" ? "Reacted ${last(cs).fields[12]}" : last(cs).fields[1]
                    }
                    set {
                        name = "pin_index"
                        value = -1
                    }
                    set {
                        name = "pinned"
                        value = false
                    }
                    for {
                        over = range(0, size(pins))
                        as = "i"
                        if {
                            when = pins[i].post_id == post.id
                            set {
                                name = "pin_index"
                                value = i
                            }
                            set {
                                name = "pinned"
                                value = pins[i].pinned == 1
                            }
                        }
                    }
                    set {
                        name = "matches"
                        value = query == "" || contains(lower(title), lower(query))
                    }
                    for {
                        over = cs
                        as = "c"
                        if {
                            when = contains(lower(c.fields[1]), lower(query))
                            set {
                                name = "matches"
                                value = true
                            }
                        }
                    }
                    if {
                        when = (size(linked) == 0 || contains(linked, post.id)) && (!unread_only || unread > 0) && matches && (!(size(started) > 0 || size(replied) > 0 || time != "any") || contains(filtered, "${post.id}"))
                        set {
                            name = "shown"
                            value = append(shown, { id = post.id, last_time = last_time, unread = unread, title = title, last = last_text, pinned = pinned, pin_index = pin_index, today = last_time != 0 && is_today(last_time) })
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
            name = "pinned_rows"
            value = []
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
                when = s.pinned
                set {
                    name = "pinned_rows"
                    value = append(pinned_rows, s)
                }
            }
            if {
                when = !s.pinned && s.today
                set {
                    name = "today_rows"
                    value = append(today_rows, s)
                }
            }
            if {
                when = !s.pinned && !s.today
                set {
                    name = "earlier_rows"
                    value = append(earlier_rows, s)
                }
            }
        }
        set {
            name = "sections"
            value = [{ name = "Pinned", rows = pinned_rows }, { name = "Today", rows = today_rows }, { name = "Earlier", rows = earlier_rows }]
        }
        set {
            name = "unread_total"
            value = sum(shown, "unread")
        }
    }
    effect {
        keys = []
        busy = "clocking"
        if {
            when = a != 0 && !searched
            call {
                name = "chat.list_post"
                into = "mine"
                user_id = me
                ops = ["user_id_eq"]
            }
            call {
                name = "graph.list_link"
                into = "about"
                b_id = a
                ops = ["b_id_eq"]
            }
            call {
                name = "graph.list_link"
                into = "bots"
                link_type = b
                ops = ["link_type_eq"]
            }
            call {
                name = "graph.list_link"
                into = "recipient_links"
                link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                ops = ["link_type_eq"]
            }
            set {
                name = "found"
                value = []
            }
            for {
                over = about
                as = "link"
                for {
                    over = [link.a_id]
                    as = "post"
                    if {
                        when = find(mine, "id", post) != -1
                        set {
                            name = "hit"
                            value = false
                        }
                        for {
                            over = recipient_links
                            as = "rl"
                            if {
                                when = rl.a_id == post && find(bots, "a_id", rl.b_id) != -1
                                set {
                                    name = "hit"
                                    value = true
                                }
                            }
                        }
                        if {
                            when = hit
                            set {
                                name = "found"
                                value = append(found, post)
                            }
                        }
                    }
                }
            }
            set {
                name = "linked"
                value = found
            }
            set {
                name = "choosing"
                value = size(found) == 0
            }
            set {
                name = "searched"
                value = true
            }
            call {
                name = "care.list_shift"
                into = "shift_rows"
                id = a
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
                    value = "${b == GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN ? "Clock in" : "Clock out"} ${slot_rows[0].user_id} - ${day_names[floor((av) / 5)]} ${capitalize(meal_names[(av) % 5])} ${person_rows[0].first_name}"
                }
            }
        }
    }
    effect {
        keys = [choosing]
        if {
            when = a != 0 && choosing
            call {
                name = "graph.list_link"
                into = "recipients"
                link_type = b
                ops = ["link_type_eq"]
            }
        }
    }
    scaffold {
        top_app_bar {
            title = "Chat"
            subtitle = unread_total == 0 ? "${size(shown)} conversations" : "${size(shown)} conversations · ${unread_total} unread"
            back = true
            tone = "primary_container"
            actions {
                icon_button {
                    icon = "FilterList"
                    description = "Filters"
                    on_click {
                        navigate {
                            screen = "care/chat/filters"
                        }
                    }
                }
            }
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
                        placeholder = "Search chats"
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
                            selected = !unread_only
                            label = "All"
                            on_click {
                                set {
                                    name = "unread_only"
                                    value = false
                                }
                            }
                        }
                        filter_chip {
                            selected = unread_only
                            label = "Unread"
                            on_click {
                                set {
                                    name = "unread_only"
                                    value = true
                                }
                            }
                        }
                        filter_chip {
                            selected = size(started) > 0
                            icon = "ArrowDropDown"
                            label {
                                text {
                                    value = size(started) == 0 ? "Started by" : "Started by ${started[0].name}"
                                    max_lines = 1
                                    width_in_max = 200
                                }
                                if {
                                    when = size(started) > 1
                                    text {
                                        value = " +${size(started) - 1}"
                                        max_lines = 1
                                    }
                                }
                            }
                            on_click {
                                navigate {
                                    screen = "care/chat/person"
                                    b = "which = \"started\""
                                }
                            }
                        }
                        filter_chip {
                            selected = size(replied) > 0
                            icon = "ArrowDropDown"
                            label {
                                text {
                                    value = size(replied) == 0 ? "Replied by" : "Replied by ${replied[0].name}"
                                    max_lines = 1
                                    width_in_max = 200
                                }
                                if {
                                    when = size(replied) > 1
                                    text {
                                        value = " +${size(replied) - 1}"
                                        max_lines = 1
                                    }
                                }
                            }
                            on_click {
                                navigate {
                                    screen = "care/chat/person"
                                    b = "which = \"replied\""
                                }
                            }
                        }
                        filter_chip {
                            selected = time != "any"
                            icon = "ArrowDropDown"
                            label = get(time_names, time)
                            on_click {
                                navigate {
                                    screen = "care/chat/time"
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
                        when = loading || clocking || filtering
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
                        when = !loading && !clocking && !filtering && size(shown) == 0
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
                                when = query == "" && !unread_only && size(started) == 0 && size(replied) == 0 && time == "any"
                                text {
                                    value = "No chats yet"
                                    style = "title_medium"
                                }
                                else {
                                    text {
                                        value = "No chats match"
                                        style = "title_medium"
                                    }
                                    text {
                                        value = "Try a name or a word from a message."
                                        style = "body_medium"
                                        color = "on_surface_variant"
                                    }
                                }
                            }
                        }
                    }
                    if {
                        when = !loading && !clocking && !filtering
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
                                        as = "post"
                                        swipe_row {
                                            key = "chat${post.id}"
                                            animate_item = true
                                            shape = "corners:${position == 0 ? 24 : 4},${position == 0 ? 24 : 4},${position == size(section.rows) - 1 ? 24 : 4},${position == size(section.rows) - 1 ? 24 : 4}"
                                            on_start_to_end {
                                                call {
                                                    name = "chat.list_read"
                                                    into = "mine_reads"
                                                    user_id = me
                                                    post_id = post.id
                                                    ops = ["user_id_eq", "post_id_eq"]
                                                }
                                                if {
                                                    when = size(mine_reads) == 0
                                                    call {
                                                        name = "chat.create_list_read"
                                                        user_id = me
                                                        post_id = post.id
                                                        timestamp = post.unread > 0 ? post.last_time : 0
                                                    }
                                                    else {
                                                        call {
                                                            name = "chat.patch_list_read_timestamp"
                                                            id = mine_reads[0].id
                                                            timestamp = post.unread > 0 ? post.last_time : 0
                                                        }
                                                    }
                                                }
                                                set {
                                                    name = "reload"
                                                    value = reload + 1
                                                }
                                            }
                                            on_end_to_start {
                                                if {
                                                    when = post.pin_index == -1
                                                    call {
                                                        name = "chat.create_pin"
                                                        user_id = me
                                                        post_id = post.id
                                                        pinned = 1
                                                    }
                                                    else {
                                                        call {
                                                            name = "chat.patch_pin_pinned"
                                                            id = pins[post.pin_index].id
                                                            pinned = post.pinned ? 0 : 1
                                                        }
                                                    }
                                                }
                                                set {
                                                    name = "reload"
                                                    value = reload + 1
                                                }
                                            }
                                            background {
                                                row {
                                                    fill_max_size = true
                                                    background = start_to_end ? "secondary_container" : "tertiary_container"
                                                    padding_horizontal = 24
                                                    align = "center"
                                                    arrangement = start_to_end ? "start" : "end"
                                                    if {
                                                        when = start_to_end
                                                        icon {
                                                            name = "MarkChatRead"
                                                            tint = "on_secondary_container"
                                                        }
                                                        spacer {
                                                            width = 12
                                                        }
                                                        text {
                                                            value = post.unread > 0 ? "Mark read" : "Mark unread"
                                                            color = "on_secondary_container"
                                                            style = "label_large"
                                                        }
                                                        else {
                                                            text {
                                                                value = post.pinned ? "Unpin" : "Pin"
                                                                color = "on_tertiary_container"
                                                                style = "label_large"
                                                            }
                                                            spacer {
                                                                width = 12
                                                            }
                                                            icon {
                                                                name = "PushPin"
                                                                tint = "on_tertiary_container"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            list_item {
                                                color = wide && post_id == post.id ? "secondary_container" : "surface_container_low"
                                                fill_max_width = true
                                                headline {
                                                    text {
                                                        value = post.title
                                                        max_lines = 1
                                                    }
                                                }
                                                supporting {
                                                    text {
                                                        value = post.last
                                                        max_lines = 1
                                                        color = post.unread > 0 ? "on_surface" : "on_surface_variant"
                                                    }
                                                }
                                                leading {
                                                    box {
                                                        size = 48
                                                        shape = chat_shapes[(post.id) % 8]
                                                        background = tones[(post.id) % 3]
                                                        content_align = "center"
                                                        text {
                                                            value = initials(post.title)
                                                            style = "title_medium"
                                                            color = on_tones[(post.id) % 3]
                                                        }
                                                    }
                                                }
                                                trailing {
                                                    column {
                                                        align = "end"
                                                        spaced_by = 6
                                                        if {
                                                            when = post.last_time != 0
                                                            text {
                                                                value = is_today(post.last_time) ? clock(post.last_time) : day(post.last_time)
                                                                style = "label_medium"
                                                                color = post.unread > 0 ? "primary" : "on_surface_variant"
                                                            }
                                                        }
                                                        if {
                                                            when = post.unread > 0
                                                            badge {
                                                                label = "${post.unread}"
                                                            }
                                                        }
                                                    }
                                                }
                                                on_click {
                                                    if {
                                                        when = post.unread > 0
                                                        call {
                                                            name = "chat.list_read"
                                                            into = "mine_reads"
                                                            user_id = me
                                                            post_id = post.id
                                                            ops = ["user_id_eq", "post_id_eq"]
                                                        }
                                                        if {
                                                            when = size(mine_reads) == 0
                                                            call {
                                                                name = "chat.create_list_read"
                                                                user_id = me
                                                                post_id = post.id
                                                                timestamp = post.last_time
                                                            }
                                                            else {
                                                                call {
                                                                    name = "chat.patch_list_read_timestamp"
                                                                    id = mine_reads[0].id
                                                                    timestamp = post.last_time
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "reload"
                                                            value = reload + 1
                                                        }
                                                    }
                                                    set {
                                                        name = "post_id"
                                                        value = post.id
                                                    }
                                                    if {
                                                        when = !wide
                                                        navigate {
                                                            screen = "care/chat/thread"
                                                            a = post.id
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
            detail {
                if {
                    when = post_id == 0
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
                            value = "Pick a chat"
                            style = "title_large"
                        }
                        text {
                            value = "Your conversations open here."
                            style = "body_medium"
                            color = "on_surface_variant"
                        }
                    }
                    else {
                        embed {
                            screen = "care-chat-convo"
                            a = post_id
                        }
                    }
                }
            }
        }
    }
    alert_dialog {
        visible = choosing && a != 0
        title = "Who do you want to talk to?"
        on_dismiss {
            back {
            }
        }
        content {
            column {
                for {
                    over = recipients
                    as = "link"
                    list_item {
                        headline = name
                        leading {
                            radio_button {
                                selected = recipient == link.a_id
                            }
                        }
                        on_click {
                            set {
                                name = "recipient"
                                value = link.a_id
                            }
                        }
                    }
                }
            }
        }
        confirm {
            text_button {
                label = "Start"
                enabled = recipient != 0
                on_click {
                    busy = "clocking"
                    set {
                        name = "choosing"
                        value = false
                    }
                    call {
                        name = "chat.create_list_post"
                        into = "created"
                        user_id = me
                        post_type = b == GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN ? CHAT_LIST_POST_POST_TYPE_CLOCK_IN : CHAT_LIST_POST_POST_TYPE_CLOCK_OUT
                        timestamp = 0
                    }
                    set {
                        name = "post_id"
                        value = created[0].id
                    }
                    call {
                        name = "graph.create_list_link"
                        a_id = post_id
                        b_id = recipient
                        link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                    }
                    call {
                        name = "graph.create_list_link"
                        a_id = post_id
                        b_id = a
                        link_type = GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
                    }
                    set {
                        name = "linked"
                        value = [post_id]
                    }
                    if {
                        when = !wide
                        navigate {
                            screen = "care/chat/thread"
                            a = post_id
                        }
                    }
                    set {
                        name = "reload"
                        value = reload + 1
                    }
                }
            }
        }
        dismiss {
            text_button {
                label = "Cancel"
                on_click {
                    back {
                    }
                }
            }
        }
    }
}
