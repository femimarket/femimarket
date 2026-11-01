screen "timesheet" {
    seed = "#6750A4"
    transition {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }
    state "day_names" {
        value = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    }
    state "month_names" {
        value = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
    }
    state "entries" {
        value = []
        local = true
        key = "ui.timesheet.entries"
        each = "id"
    }
    state "draft" {
        value = null
        local = true
        key = "ui.timesheet.draft"
    }
    state "rows" {
        value = []
    }
    state "totals" {
        value = []
    }
    state "search" {
        value = ""
    }
    state "searching" {
        value = false
    }
    state "matches" {
        value = []
    }

    effect {
        keys = [entries]
        set {
            name = "rows"
            value = reverse(sort_by(reverse(sort_by(entries, "time_from")), "date"))
        }
        set {
            name = "totals"
            value = []
        }
        for {
            over = rows
            as = "e"
            set {
                name = "totals"
                value = append(totals, (e.live_in_care ? 8.58 : 0) + e.long_shift_hours + (e.waking_night ? 9 : 0) + (e.sleep_in ? 5 : 0) + e.standard_hours + (e.forty_five_mins ? 0.75 : 0) + (e.thirty_mins ? 0.5 : 0))
            }
        }
    }

    effect {
        keys = [rows, search]
        set {
            name = "matches"
            value = []
        }
        if {
            when = !blank(search)
            for {
                over = range(0, size(rows))
                as = "i"
                if {
                    when = contains(lower("${day_names[weekday(rows[i].date) - 1]} ${day_of_month(rows[i].date)} ${month_names[month(rows[i].date) - 1]} ${year(rows[i].date)}"), lower(search)) || contains(clock_minutes(rows[i].time_from), search) || contains(clock_minutes(rows[i].time_to), search) || contains(lower(rows[i].initials), lower(search)) || contains(lower(rows[i].postcode), lower(search))
                    set {
                        name = "matches"
                        value = append(matches, i)
                    }
                }
            }
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Timesheet"
            back = true
            actions {
                icon_button {
                    icon = "Search"
                    description = "Search entries"
                    on_click {
                        set {
                            name = "searching"
                            value = true
                        }
                    }
                }
                icon_button {
                    icon = "Summarize"
                    description = "Summary"
                    on_click {
                        navigate {
                            screen = "timesheet/summary"
                        }
                    }
                }
                icon_button {
                    icon = "Person"
                    description = "Staff details"
                    on_click {
                        navigate {
                            screen = "timesheet/staff"
                        }
                    }
                }
            }
            below {
                expanded_search {
                    into = "search"
                    expanded = "searching"
                    placeholder = "Search entries"
                    results {
                        if {
                            when = !blank(search) && size(matches) == 0
                            list_item {
                                headline = "No entries match \"${search}\""
                                color = "transparent"
                            }
                        }
                        lazy_column {
                            padding_start = 16
                            padding_end = 16
                            padding_top = 16
                            padding_bottom = 16
                            spaced_by = "segmented"
                            for {
                                over = range(0, size(matches))
                                as = "m"
                                segmented_list_item {
                                    key = rows[matches[m]].id
                                    index = m
                                    count = size(matches)
                                    color = "surface_container"
                                    overline = "${day_names[weekday(rows[matches[m]].date) - 1]} ${day_of_month(rows[matches[m]].date)} ${month_names[month(rows[matches[m]].date) - 1]} ${year(rows[matches[m]].date)}"
                                    headline = "${clock_minutes(rows[matches[m]].time_from)} – ${clock_minutes(rows[matches[m]].time_to)}"
                                    supporting = "${rows[matches[m]].initials}, ${rows[matches[m]].postcode}"
                                    trailing {
                                        text {
                                            value = "${floor(round(totals[matches[m]] * 100) / 100)}.${pad(round(totals[matches[m]] * 100) % 100, 2)} hrs"
                                            style = "body_large"
                                        }
                                    }
                                    on_click {
                                        set {
                                            name = "draft"
                                            value = rows[matches[m]]
                                        }
                                        navigate {
                                            screen = "timesheet/entry"
                                            a = rows[matches[m]].id
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        floating_action_button {
            extended_fab {
                label = "New entry"
                icon = "Add"
                on_click {
                    set {
                        name = "draft"
                        value = { id = now(), date = today(), time_from = null, time_to = null, initials = "", postcode = "", live_in_care = false, long_shift_hours = 0, waking_night = false, sleep_in = false, standard_hours = 0, forty_five_mins = false, thirty_mins = false }
                    }
                    navigate {
                        screen = "timesheet/entry"
                        a = 0
                    }
                }
            }
        }
        if {
            when = size(rows) == 0
            box {
                fill_max_size = true
                content_align = "center"
                text {
                    value = "No entries yet"
                    style = "body_large"
                    color = "on_surface_variant"
                }
            }
        }
        lazy_column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = 720
            padding_start = 16
            padding_end = 16
            padding_bottom = 88
            spaced_by = "segmented"
            for {
                over = range(0, size(rows))
                as = "i"
                if {
                    when = find(rows, "date", rows[i].date) == i
                    sticky_header {
                        key = "day-${rows[i].date}"
                        text {
                            value = "${day_names[weekday(rows[i].date) - 1]} ${day_of_month(rows[i].date)} ${month_names[month(rows[i].date) - 1]} ${year(rows[i].date)}"
                            style = "title_small"
                            color = "primary"
                            fill_max_width = true
                            background = "surface"
                            padding_top = 16
                            padding_bottom = 8
                        }
                    }
                }
                segmented_list_item {
                    key = rows[i].id
                    index = i - find(rows, "date", rows[i].date)
                    count = count_where(rows, "date", rows[i].date)
                    color = "surface_container"
                    headline = "${clock_minutes(rows[i].time_from)} – ${clock_minutes(rows[i].time_to)}"
                    supporting = "${rows[i].initials}, ${rows[i].postcode}"
                    trailing {
                        text {
                            value = "${floor(round(totals[i] * 100) / 100)}.${pad(round(totals[i] * 100) % 100, 2)} hrs"
                            style = "body_large"
                        }
                    }
                    on_click {
                        set {
                            name = "draft"
                            value = rows[i]
                        }
                        navigate {
                            screen = "timesheet/entry"
                            a = rows[i].id
                        }
                    }
                }
            }
        }
    }
}
