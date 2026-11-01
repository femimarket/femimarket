id = 29
screen "splash" {
    state "footer" {
        value = "EARN $FEMI LTD · Company No. SC604284 · Registered in Scotland · 63 Dunnock House, Dunnock Road, Dunfermline, KY11 8QE · "
    }
    state "apps" {
        value = [
            { name = "Care work", icon = "Work", color = "#1565C0", screen = "" },
            { name = "Homecare", icon = "VolunteerActivism", color = "#00897B", screen = "splash_homecare" },
            { name = "Music", icon = "MusicNote", color = "#8E24AA", screen = "music/login" },
            { name = "Timesheet", icon = "Schedule", color = "#EF6C00", screen = "timesheet" },
            { name = "Rota", icon = "CalendarMonth", color = "#2E7D32", screen = "rota/login" },
            { name = "Logs", icon = "Description", color = "#455A64", screen = "log/login" },
        ]
    }
    state "recent" {
        value = []
        local = true
    }
    state "query" {
        value = ""
    }
    state "expanded" {
        value = false
    }
    state "matches" {
        value = size(apps)
    }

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
                when = contains(lower(app.name), lower(query))
                set {
                    name = "matches"
                    value = matches + 1
                }
            }
        }
    }

    scaffold {
        app_bar_with_search {
            into = "query"
            expanded = "expanded"
            placeholder = "Search apps"
            results {
                if {
                    when = matches == 0
                    list_item {
                        headline = "No apps match \"${query}\""
                        color = "transparent"
                    }
                }
                lazy_column {
                    for {
                        over = apps
                        as = "app"
                        if {
                            when = contains(lower(app.name), lower(query))
                            list_item {
                                key = app.name
                                headline = app.name
                                color = "transparent"
                                leading {
                                    box {
                                        size = 40
                                        shape = "medium"
                                        background = app.color
                                        content_align = "center"
                                        icon {
                                            name = app.icon
                                            tint = "#FFFFFF"
                                        }
                                    }
                                }
                                on_click {
                                    set {
                                        name = "expanded"
                                        value = false
                                    }
                                    set {
                                        name = "recent"
                                        value = slice(append(remove(recent, app.name), app.name), max(0, size(remove(recent, app.name)) - 4), size(remove(recent, app.name)) + 1)
                                    }
                                    if {
                                        when = app.screen == "splash_homecare"
                                        navigate {
                                            screen = "splash_homecare"
                                        }
                                    }
                                    if {
                                        when = app.screen == "music/login"
                                        navigate {
                                            screen = "music/login"
                                        }
                                    }
                                    if {
                                        when = app.screen == "timesheet"
                                        navigate {
                                            screen = "timesheet"
                                        }
                                    }
                                    if {
                                        when = app.screen == "rota/login"
                                        navigate {
                                            screen = "rota/login"
                                        }
                                    }
                                    if {
                                        when = app.screen == "log/login"
                                        navigate {
                                            screen = "log/login"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        bottom_bar {
            text {
                value = join([footer, footer, footer, footer, footer, footer, footer, footer], "")
                style = "label_small"
                color = "on_surface_variant"
                max_lines = 1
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
            padding_horizontal = 16
            scroll = "vertical"
            spaced_by = 16
            if {
                when = size(recent) > 0
                text {
                    value = "Recent"
                    style = "title_small"
                    color = "primary"
                }
                flow_row {
                    fill_max_width = true
                    spaced_by = 4
                    vertical_spaced_by = 16
                    for {
                        over = reverse(recent)
                        as = "name"
                        for {
                            over = apps
                            as = "app"
                            if {
                                when = app.name == name
                                column {
                                    width = 88
                                    align = "center"
                                    spaced_by = 6
                                    shape = "medium"
                                    padding_vertical = 4
                                    on_click {
                                        set {
                                            name = "recent"
                                            value = slice(append(remove(recent, app.name), app.name), max(0, size(remove(recent, app.name)) - 4), size(remove(recent, app.name)) + 1)
                                        }
                                        if {
                                            when = app.screen == "splash_homecare"
                                            navigate {
                                                screen = "splash_homecare"
                                            }
                                        }
                                        if {
                                            when = app.screen == "music/login"
                                            navigate {
                                                screen = "music/login"
                                            }
                                        }
                                        if {
                                            when = app.screen == "timesheet"
                                            navigate {
                                                screen = "timesheet"
                                            }
                                        }
                                        if {
                                            when = app.screen == "rota/login"
                                            navigate {
                                                screen = "rota/login"
                                            }
                                        }
                                        if {
                                            when = app.screen == "log/login"
                                            navigate {
                                                screen = "log/login"
                                            }
                                        }
                                    }
                                    box {
                                        size = 60
                                        shape = "large"
                                        background = app.color
                                        content_align = "center"
                                        icon {
                                            name = app.icon
                                            size = 28
                                            tint = "#FFFFFF"
                                        }
                                    }
                                    text {
                                        value = app.name
                                        style = "label_medium"
                                        max_lines = 2
                                    }
                                }
                            }
                        }
                    }
                }
                divider {
                    fill_max_width = true
                }
            }
            flow_row {
                fill_max_width = true
                spaced_by = 4
                vertical_spaced_by = 16
                for {
                    over = apps
                    as = "app"
                    column {
                        width = 88
                        align = "center"
                        spaced_by = 6
                        shape = "medium"
                        padding_vertical = 4
                        on_click {
                            set {
                                name = "recent"
                                value = slice(append(remove(recent, app.name), app.name), max(0, size(remove(recent, app.name)) - 4), size(remove(recent, app.name)) + 1)
                            }
                            if {
                                when = app.screen == "splash_homecare"
                                navigate {
                                    screen = "splash_homecare"
                                }
                            }
                            if {
                                when = app.screen == "music/login"
                                navigate {
                                    screen = "music/login"
                                }
                            }
                            if {
                                when = app.screen == "timesheet"
                                navigate {
                                    screen = "timesheet"
                                }
                            }
                            if {
                                when = app.screen == "rota/login"
                                navigate {
                                    screen = "rota/login"
                                }
                            }
                            if {
                                when = app.screen == "log/login"
                                navigate {
                                    screen = "log/login"
                                }
                            }
                        }
                        box {
                            size = 60
                            shape = "large"
                            background = app.color
                            content_align = "center"
                            icon {
                                name = app.icon
                                size = 28
                                tint = "#FFFFFF"
                            }
                        }
                        text {
                            value = app.name
                            style = "label_medium"
                            max_lines = 2
                        }
                    }
                }
            }
        }
    }
}
