screen "splash" {
    transition {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 300
    }
    // Every app the page lists: its icon and video are files in the splash folder's assets.
    // The company line the footer scrolls, each copy ending in a dot so the loop joins without a gap.
    state "company" {
        value = "EARN $FEMI LTD · Company No. SC604284 · Registered in Scotland · 63 Dunnock House, Dunnock Road, Dunfermline, KY11 8QE · "
    }
    state "apps" {
        value = [
            { name = "Songs", line = "Search, play and explore your songs", category = "Music", maker = "thebestapps", icon = "music.png", video = "songs.mp4", path = "music_songs", source = "" },
            { name = "Timesheet", line = "Log your hours each day and hand them in", category = "Work", maker = "thebestapps", icon = "timesheet.png", video = "timesheet.mp4", path = "timesheet", source = "" },
            { name = "Lyrics", line = "Write lyrics, then time each word to your song", category = "Music", maker = "thebestapps", icon = "lyrics.png", video = "lyrics.mp4", path = "lyrics", source = "" }
        ]
    }
    state "categories" {
        value = ["Music", "Work"]
    }
    // Set from the navigation's b: the category whose view this is; empty on the index.
    state "category" {
        value = ""
    }
    state "query" {
        value = ""
    }
    state "matches" {
        value = 0
    }
    // The paths of the apps pinned on this device.
    state "pinned" {
        value = []
        local = true
        key = "ui.splash.pinned"
    }
    // The paths of the apps launched on this device, oldest first, at most 5.
    state "recent" {
        value = []
        local = true
        key = "ui.splash.recent"
    }
    state "sheet" {
        value = null
    }
    state "sheet_opened" {
        value = 0
    }
    state "tapped" {
        value = ""
    }
    # Which group of tiles the tapped tile is in: an app can show in more than one.
    state "tapped_group" {
        value = ""
    }
    state "taps" {
        value = 0
    }
    state "launching" {
        value = ""
    }
    state "launch_via" {
        value = 0
    }

    load {
        if {
            when = category == ""
            call {
                name = "http.post"
                url = "${api_url()}/api/splash/log"
                body = bytes_put_number(bytes_new(640), 94, 1, 10)
                or = ""
            }
            else {
                call {
                    name = "http.post"
                    url = "${api_url()}/api/splash/log"
                    body = bytes_put_text(bytes_put_number(bytes_new(640), 94, 1, 11), 208, category)
                    or = ""
                }
            }
        }
    }

    // A tap: a pinned app opens at once, any other app opens its sheet.
    effect {
        keys = [taps]
        if {
            when = taps > 0 && contains(pinned, tapped)
            set {
                name = "launch_via"
                value = 4
            }
            set {
                name = "launching"
                value = tapped
            }
        }
        if {
            when = taps > 0 && !contains(pinned, tapped)
            for {
                over = apps
                as = "app"
                if {
                    when = app.path == tapped
                    set {
                        name = "sheet"
                        value = app
                    }
                    set {
                        name = "sheet_opened"
                        value = now()
                    }
                    call {
                        name = "http.post"
                        url = "${api_url()}/api/splash/log"
                        body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 1), 144, app.path)
                        or = ""
                    }
                }
            }
        }
    }

    // A launch: first in recent, logged, then the app's page.
    effect {
        keys = [launching]
        if {
            when = launching != ""
            set {
                name = "recent"
                value = append(remove(recent, launching), launching)
            }
            set {
                name = "recent"
                value = slice(recent, max(0, size(recent) - 5), size(recent))
            }
            call {
                name = "http.post"
                url = "${api_url()}/api/splash/log"
                body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 13), 95, 1, launch_via), 84, 4, launch_via == 3 ? now() - sheet_opened : 0), 144, launching)
                or = ""
            }
        if {
            when = launching == "music_songs"
            navigate {
                screen = "music_songs/index"
            }
        }
        if {
            when = launching == "timesheet"
            navigate {
                screen = "timesheet"
            }
        }
        if {
            when = launching == "lyrics"
            navigate {
                screen = "lyrics"
            }
        }
        if {
            when = launching == "apps/beat-maker"
            navigate {
                screen = "apps/beat-maker"
            }
        }
        if {
            when = launching == "apps/step-count"
            navigate {
                screen = "apps/step-count"
            }
        }
        if {
            when = launching == "apps/sleep-log"
            navigate {
                screen = "apps/sleep-log"
            }
        }
        if {
            when = launching == "apps/budget"
            navigate {
                screen = "apps/budget"
            }
        }
        if {
            when = launching == "apps/split-bill"
            navigate {
                screen = "apps/split-bill"
            }
        }
        if {
            when = launching == "apps/flash-cards"
            navigate {
                screen = "apps/flash-cards"
            }
        }
        if {
            when = launching == "apps/word-of-day"
            navigate {
                screen = "apps/word-of-day"
            }
        }
        if {
            when = launching == "apps/unit-convert"
            navigate {
                screen = "apps/unit-convert"
            }
        }
        if {
            when = launching == "apps/qr-scan"
            navigate {
                screen = "apps/qr-scan"
            }
        }
        if {
            when = launching == "apps/timer"
            navigate {
                screen = "apps/timer"
            }
        }
            set {
                name = "launching"
                value = ""
            }
        }
    }

    // A search: how many apps match, logged once typing pauses.
    effect {
        keys = [query]
        set {
            name = "matches"
            value = 0
        }
        for {
            over = apps
            as = "app"
            if {
                when = contains(lower(app.name), lower(query)) && (category == "" || app.category == category)
                set {
                    name = "matches"
                    value = matches + 1
                }
            }
        }
        if {
            when = query != ""
            wait {
                millis = 800
            }
            call {
                name = "http.post"
                url = "${api_url()}/api/splash/log"
                body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 17), 88, 4, matches), 240, query)
                or = ""
            }
        }
    }

    if {
        when = category != ""
        scaffold {
            top_app_bar {
                title = category
                back = true
            }
            column {
                fill_max_size = true
                wrap_content_width = "center"
                width_in_max = 760
                fill_max_width = true
                padding = 16
                scroll = "vertical"
                flow_row {
                    fill_max_width = true
                    spaced_by = 8
                    vertical_spaced_by = 16
                    for {
                        over = apps
                        as = "app"
                        if {
                            when = app.category == category
                            column {
                                width = 112
                                spaced_by = 6
                                shape = "medium"
                                padding = 4
                                on_click {
                                    set {
                                        name = "tapped"
                                        value = app.path
                                    }
                                    set {
                                        name = "tapped_group"
                                        value = "group_1"
                                    }
                                    set {
                                        name = "taps"
                                        value = taps + 1
                                    }
                                }
                                on_long_press {
                                    set {
                                        name = "sheet"
                                        value = app
                                    }
                                    set {
                                        name = "sheet_opened"
                                        value = now()
                                    }
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/splash/log"
                                        body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                        or = ""
                                    }
                                }
                                box {
                                    # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                    shared_bounds = tapped == app.path && tapped_group == "group_1" ? "app_${app.path}" : ""
                                    resize_mode = "remeasure_to_bounds"
                                    size = 72
                                    image {
                                        url = "${api_url()}/api/splash/file/${app.icon}"
                                        size = 72
                                        shape = "large"
                                        content_scale = "crop"
                                        description = "${app.name} icon"
                                    }
                                    if {
                                        when = contains(pinned, app.path)
                                        box {
                                            align = "top_end"
                                            size = 24
                                            shape = "circle"
                                            background = "primary"
                                            content_align = "center"
                                            icon {
                                                name = "PushPin"
                                                size = 14
                                                tint = "on_primary"
                                                description = "Pinned"
                                            }
                                        }
                                    }
                                }
                                text {
                                    value = app.name
                                    style = "label_large"
                                    max_lines = 1
                                }
                                text {
                                    value = app.line
                                    style = "body_small"
                                    color = "on_surface_variant"
                                    max_lines = 2
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if {
        when = category == ""
        scaffold {
            // Eight copies are wider than any window, so the line always moves and a resize never restarts it.
            bottom_bar {
                text {
                    value = "${company}${company}${company}${company}${company}${company}${company}${company}"
                    style = "label_small"
                    color = "on_surface_variant"
                    fill_max_width = true
                    padding = 16
                    marquee = true
                }
            }
            column {
                fill_max_size = true
                wrap_content_width = "center"
                width_in_max = 760
                fill_max_width = true
                padding = 16
                scroll = "vertical"
                spaced_by = 16
                text {
                    value = "Discover"
                    style = "headline_medium"
                }
                search_bar {
                    into = "query"
                    placeholder = "Search apps"
                    description = "Search apps by name"
                    fill_max_width = true
                }
                if {
                    when = query != "" && matches == 0
                    text {
                        value = "No apps match"
                        style = "body_large"
                        color = "on_surface_variant"
                    }
                }
                if {
                    when = query != ""
                    flow_row {
                        fill_max_width = true
                        spaced_by = 8
                        vertical_spaced_by = 16
                        for {
                            over = apps
                            as = "app"
                            if {
                                when = contains(lower(app.name), lower(query))
                                column {
                                    width = 112
                                    spaced_by = 6
                                    shape = "medium"
                                    padding = 4
                                    on_click {
                                        set {
                                            name = "tapped"
                                            value = app.path
                                        }
                                        set {
                                            name = "tapped_group"
                                            value = "group_2"
                                        }
                                        set {
                                            name = "taps"
                                            value = taps + 1
                                        }
                                    }
                                    on_long_press {
                                        set {
                                            name = "sheet"
                                            value = app
                                        }
                                        set {
                                            name = "sheet_opened"
                                            value = now()
                                        }
                                        call {
                                            name = "http.post"
                                            url = "${api_url()}/api/splash/log"
                                            body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                            or = ""
                                        }
                                    }
                                    box {
                                        # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                        shared_bounds = tapped == app.path && tapped_group == "group_2" ? "app_${app.path}" : ""
                                        resize_mode = "remeasure_to_bounds"
                                        size = 72
                                        image {
                                            url = "${api_url()}/api/splash/file/${app.icon}"
                                            size = 72
                                            shape = "large"
                                            content_scale = "crop"
                                            description = "${app.name} icon"
                                        }
                                        if {
                                            when = contains(pinned, app.path)
                                            box {
                                                align = "top_end"
                                                size = 24
                                                shape = "circle"
                                                background = "primary"
                                                content_align = "center"
                                                icon {
                                                    name = "PushPin"
                                                    size = 14
                                                    tint = "on_primary"
                                                    description = "Pinned"
                                                }
                                            }
                                        }
                                    }
                                    text {
                                        value = app.name
                                        style = "label_large"
                                        max_lines = 1
                                    }
                                    text {
                                        value = app.line
                                        style = "body_small"
                                        color = "on_surface_variant"
                                        max_lines = 2
                                    }
                                }
                            }
                        }
                    }
                }
                if {
                    when = query == "" && size(pinned) > 0
                    row {
                        fill_max_width = true
                        spaced_by = 8
                        align = "center"
                        text {
                            value = "Pinned"
                            style = "title_medium"
                        }
                        badge {
                            label = "${size(pinned)}"
                            color = "primary"
                            content_color = "on_primary"
                        }
                    }
                    row {
                        fill_max_width = true
                        scroll = "horizontal"
                        spaced_by = 8
                        for {
                            over = pinned
                            as = "path"
                            for {
                                over = apps
                                as = "app"
                                if {
                                    when = app.path == path
                                    column {
                                        width = 112
                                        spaced_by = 6
                                        shape = "medium"
                                        padding = 4
                                        on_click {
                                            set {
                                                name = "tapped"
                                                value = app.path
                                            }
                                            set {
                                                name = "tapped_group"
                                                value = "group_3"
                                            }
                                            set {
                                                name = "taps"
                                                value = taps + 1
                                            }
                                        }
                                        on_long_press {
                                            set {
                                                name = "sheet"
                                                value = app
                                            }
                                            set {
                                                name = "sheet_opened"
                                                value = now()
                                            }
                                            call {
                                                name = "http.post"
                                                url = "${api_url()}/api/splash/log"
                                                body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                                or = ""
                                            }
                                        }
                                        box {
                                            # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                            shared_bounds = tapped == app.path && tapped_group == "group_3" ? "app_${app.path}" : ""
                                            resize_mode = "remeasure_to_bounds"
                                            size = 72
                                            image {
                                                url = "${api_url()}/api/splash/file/${app.icon}"
                                                size = 72
                                                shape = "large"
                                                content_scale = "crop"
                                                description = "${app.name} icon"
                                            }
                                            if {
                                                when = contains(pinned, app.path)
                                                box {
                                                    align = "top_end"
                                                    size = 24
                                                    shape = "circle"
                                                    background = "primary"
                                                    content_align = "center"
                                                    icon {
                                                        name = "PushPin"
                                                        size = 14
                                                        tint = "on_primary"
                                                        description = "Pinned"
                                                    }
                                                }
                                            }
                                        }
                                        text {
                                            value = app.name
                                            style = "label_large"
                                            max_lines = 1
                                        }
                                        text {
                                            value = app.line
                                            style = "body_small"
                                            color = "on_surface_variant"
                                            max_lines = 2
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if {
                    when = query == "" && size(recent) > 0
                    row {
                        fill_max_width = true
                        align = "center"
                        text {
                            value = "Recent"
                            style = "title_medium"
                            weight = 1
                        }
                        text_button {
                            label = "Clear"
                            description = "Clear recent apps"
                            on_click {
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/splash/log"
                                    body = bytes_put_number(bytes_new(640), 94, 1, 16)
                                    or = ""
                                }
                                set {
                                    name = "recent"
                                    value = []
                                }
                            }
                        }
                    }
                    row {
                        fill_max_width = true
                        scroll = "horizontal"
                        spaced_by = 8
                        for {
                            over = reverse(recent)
                            as = "path"
                            for {
                                over = apps
                                as = "app"
                                if {
                                    when = app.path == path
                                    column {
                                        width = 112
                                        spaced_by = 6
                                        shape = "medium"
                                        padding = 4
                                        on_click {
                                            set {
                                                name = "tapped"
                                                value = app.path
                                            }
                                            set {
                                                name = "tapped_group"
                                                value = "group_4"
                                            }
                                            set {
                                                name = "taps"
                                                value = taps + 1
                                            }
                                        }
                                        on_long_press {
                                            set {
                                                name = "sheet"
                                                value = app
                                            }
                                            set {
                                                name = "sheet_opened"
                                                value = now()
                                            }
                                            call {
                                                name = "http.post"
                                                url = "${api_url()}/api/splash/log"
                                                body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                                or = ""
                                            }
                                        }
                                        box {
                                            # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                            shared_bounds = tapped == app.path && tapped_group == "group_4" ? "app_${app.path}" : ""
                                            resize_mode = "remeasure_to_bounds"
                                            size = 72
                                            image {
                                                url = "${api_url()}/api/splash/file/${app.icon}"
                                                size = 72
                                                shape = "large"
                                                content_scale = "crop"
                                                description = "${app.name} icon"
                                            }
                                            if {
                                                when = contains(pinned, app.path)
                                                box {
                                                    align = "top_end"
                                                    size = 24
                                                    shape = "circle"
                                                    background = "primary"
                                                    content_align = "center"
                                                    icon {
                                                        name = "PushPin"
                                                        size = 14
                                                        tint = "on_primary"
                                                        description = "Pinned"
                                                    }
                                                }
                                            }
                                        }
                                        text {
                                            value = app.name
                                            style = "label_large"
                                            max_lines = 1
                                        }
                                        text {
                                            value = app.line
                                            style = "body_small"
                                            color = "on_surface_variant"
                                            max_lines = 2
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if {
                    when = query == ""
            row {
                fill_max_width = true
                align = "center"
                text {
                    value = "Music"
                    style = "title_medium"
                    weight = 1
                }
                text_button {
                    label = "See all"
                    description = "See all Music"
                    on_click {
                        navigate {
                            screen = ""
                            b = "category=Music"
                        }
                    }
                }
            }
            row {
                fill_max_width = true
                scroll = "horizontal"
                spaced_by = 8
                for {
                    over = apps
                    as = "app"
                    if {
                        when = app.category == "Music"
                        column {
                            width = 112
                            spaced_by = 6
                            shape = "medium"
                            padding = 4
                            on_click {
                                set {
                                    name = "tapped"
                                    value = app.path
                                }
                                set {
                                    name = "tapped_group"
                                    value = "group_5"
                                }
                                set {
                                    name = "taps"
                                    value = taps + 1
                                }
                            }
                            on_long_press {
                                set {
                                    name = "sheet"
                                    value = app
                                }
                                set {
                                    name = "sheet_opened"
                                    value = now()
                                }
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/splash/log"
                                    body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                    or = ""
                                }
                            }
                            box {
                                # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                shared_bounds = tapped == app.path && tapped_group == "group_5" ? "app_${app.path}" : ""
                                resize_mode = "remeasure_to_bounds"
                                size = 72
                                image {
                                    url = "${api_url()}/api/splash/file/${app.icon}"
                                    size = 72
                                    shape = "large"
                                    content_scale = "crop"
                                    description = "${app.name} icon"
                                }
                                if {
                                    when = contains(pinned, app.path)
                                    box {
                                        align = "top_end"
                                        size = 24
                                        shape = "circle"
                                        background = "primary"
                                        content_align = "center"
                                        icon {
                                            name = "PushPin"
                                            size = 14
                                            tint = "on_primary"
                                            description = "Pinned"
                                        }
                                    }
                                }
                            }
                            text {
                                value = app.name
                                style = "label_large"
                                max_lines = 1
                            }
                            text {
                                value = app.line
                                style = "body_small"
                                color = "on_surface_variant"
                                max_lines = 2
                            }
                        }
                    }
                }
            }
            row {
                fill_max_width = true
                align = "center"
                text {
                    value = "Work"
                    style = "title_medium"
                    weight = 1
                }
                text_button {
                    label = "See all"
                    description = "See all Work"
                    on_click {
                        navigate {
                            screen = ""
                            b = "category=Work"
                        }
                    }
                }
            }
            row {
                fill_max_width = true
                scroll = "horizontal"
                spaced_by = 8
                for {
                    over = apps
                    as = "app"
                    if {
                        when = app.category == "Work"
                        column {
                            width = 112
                            spaced_by = 6
                            shape = "medium"
                            padding = 4
                            on_click {
                                set {
                                    name = "tapped"
                                    value = app.path
                                }
                                set {
                                    name = "tapped_group"
                                    value = "group_6"
                                }
                                set {
                                    name = "taps"
                                    value = taps + 1
                                }
                            }
                            on_long_press {
                                set {
                                    name = "sheet"
                                    value = app
                                }
                                set {
                                    name = "sheet_opened"
                                    value = now()
                                }
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/splash/log"
                                    body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 94, 1, 12), 95, 1, 2), 144, app.path)
                                    or = ""
                                }
                            }
                            box {
                                # The tapped tile's icon and the app it opens carry one shared name, so the app grows out of the icon.
                                shared_bounds = tapped == app.path && tapped_group == "group_6" ? "app_${app.path}" : ""
                                resize_mode = "remeasure_to_bounds"
                                size = 72
                                image {
                                    url = "${api_url()}/api/splash/file/${app.icon}"
                                    size = 72
                                    shape = "large"
                                    content_scale = "crop"
                                    description = "${app.name} icon"
                                }
                                if {
                                    when = contains(pinned, app.path)
                                    box {
                                        align = "top_end"
                                        size = 24
                                        shape = "circle"
                                        background = "primary"
                                        content_align = "center"
                                        icon {
                                            name = "PushPin"
                                            size = 14
                                            tint = "on_primary"
                                            description = "Pinned"
                                        }
                                    }
                                }
                            }
                            text {
                                value = app.name
                                style = "label_large"
                                max_lines = 1
                            }
                            text {
                                value = app.line
                                style = "body_small"
                                color = "on_surface_variant"
                                max_lines = 2
                            }
                        }
                    }
                }
            }
                }
            }
        }
    }
    bottom_sheet {
        visible = sheet != null
        expanded = true
        on_dismiss {
            set {
                name = "sheet"
                value = null
            }
        }
        if {
            when = sheet != null
            column {
                fill_max_width = true
                padding_horizontal = 16
                padding_bottom = 16
                spaced_by = 12
                row {
                    fill_max_width = true
                    spaced_by = 12
                    align = "center"
                    image {
                        url = "${api_url()}/api/splash/file/${sheet.icon}"
                        size = 56
                        shape = "large"
                        content_scale = "crop"
                        description = "${sheet.name} icon"
                    }
                    column {
                        weight = 1
                        spaced_by = 2
                        text {
                            value = sheet.name
                            style = "title_large"
                            max_lines = 1
                        }
                        text {
                            value = sheet.maker
                            style = "label_medium"
                            color = "on_surface_variant"
                            max_lines = 1
                        }
                        text {
                            value = sheet.category
                            style = "label_medium"
                            color = "primary"
                            max_lines = 1
                        }
                    }
                    if {
                        when = sheet.source != ""
                        text_button {
                            label = "Source"
                            on_click {
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/splash/log"
                                    body = bytes_put_text(bytes_put_number(bytes_new(640), 94, 1, 18), 144, sheet.path)
                                    or = ""
                                }
                                open_uri {
                                    url = sheet.source
                                }
                            }
                        }
                    }
                }
                video {
                    url = "${api_url()}/api/splash/file/${sheet.video}"
                    fill_max_width = true
                    aspect_ratio = 1.7778
                    shape = "large"
                    loop = true
                    muted = true
                    content_scale = "crop"
                    description = "${sheet.name} preview"
                    on_error {
                        call {
                            name = "http.post"
                            url = "${api_url()}/api/splash/log"
                            body = bytes_put_text(bytes_put_number(bytes_new(640), 94, 1, 19), 144, sheet.path)
                            or = ""
                        }
                    }
                }
                text {
                    value = sheet.line
                    style = "body_medium"
                    max_lines = 3
                }
                button_group {
                    fill_max_width = true
                    connected = true
                    toggle_button {
                        icon = "PushPin"
                        checked = contains(pinned, sheet.path)
                        outlined = true
                        weight = 1
                        height = 56
                        description = contains(pinned, sheet.path) ? "Unpin" : "Pin"
                        on_click {
                            if {
                                when = contains(pinned, sheet.path)
                                call {
                                    name = "http.post"
                                    url = "${api_url()}/api/splash/log"
                                    body = bytes_put_text(bytes_put_number(bytes_new(640), 94, 1, 15), 144, sheet.path)
                                    or = ""
                                }
                                set {
                                    name = "pinned"
                                    value = remove(pinned, sheet.path)
                                }
                                else {
                                    call {
                                        name = "http.post"
                                        url = "${api_url()}/api/splash/log"
                                        body = bytes_put_text(bytes_put_number(bytes_new(640), 94, 1, 14), 144, sheet.path)
                                        or = ""
                                    }
                                    set {
                                        name = "pinned"
                                        value = append(pinned, sheet.path)
                                    }
                                }
                            }
                        }
                    }
                    button {
                        label = "Launch"
                        icon = "RocketLaunch"
                        weight = 3
                        height = 56
                        on_click {
                            set {
                                name = "launch_via"
                                value = 3
                            }
                            set {
                                name = "launching"
                                value = sheet.path
                            }
                            set {
                                name = "sheet"
                                value = null
                            }
                        }
                    }
                }
            }
        }
    }
}
