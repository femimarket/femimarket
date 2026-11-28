// The summary: the week's worked time as the title, then each day with its time set large and a bar against the
// week's longest day, read from the entries on this phone. Tap a day to see its entries on the entries screen; History
// lists the weeks before.
screen "timesheet_summary" {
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
    // The entries on this phone, the same ones Today keeps.
    state "entries" {
        value = []
        local = true
        key = "timesheet.entries"
        each = "made"
    }
    // The day Today showed, days since 1970, given when Today opens the summary; empty for today.
    state "pick_day" {
        value = ""
    }
    // Today, the first day of this week and of the week shown, days since 1970; a week starts on the day ISO counts
    // as its first.
    state "today_day" {
        value = 0
    }
    state "this_week" {
        value = 0
    }
    state "week_start" {
        value = 0
    }
    // week or history.
    state "view" {
        value = "week"
    }
    state "months" {
        value = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
    }
    // The week shown in words: "Week 45 · 2 – 8 November", its number being the ISO week of its Thursday.
    state "week_title" {
        value = ""
    }
    state "weekdays" {
        value = ["MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY"]
    }
    // Worked out again on every change, from handed-in entries only: each day's { day, worked, entries }; the week's
    // worked time, its longest day, how many days have an entry handed in and their names; and every earlier week's
    // { start, title, worked }.
    state "days" {
        value = []
    }
    state "week_worked" {
        value = 0
    }
    state "week_text" {
        value = ""
    }
    state "longest" {
        value = 0
    }
    state "handed_days" {
        value = 0
    }
    state "handed_names" {
        value = ""
    }
    state "weeks" {
        value = []
    }
    // Working values of the steps below.
    state "title_of" {
        value = ""
    }
    state "thursday" {
        value = 0
    }
    state "day_worked" {
        value = 0
    }
    state "day_count" {
        value = 0
    }
    state "entry_worked" {
        value = 0
    }
    state "start_of" {
        value = 0
    }
    state "place" {
        value = -1
    }

    load {
        set {
            name = "today_day"
            value = floor(today() / 86400000)
        }
        set {
            name = "this_week"
            value = today_day - weekday(today_day * 86400000) + 1
        }
        set {
            name = "week_start"
            value = pick_day != "" ? number(pick_day) - weekday(number(pick_day) * 86400000) + 1 : this_week
        }
    }

    // Each day of the week: its handed-in entries and its worked time (every Time span from start to end, an end before
    // the start being the next morning, less every length taken off).
    effect {
        keys = [entries, week_start]
        set {
            name = "days"
            value = []
        }
        set {
            name = "week_worked"
            value = 0
        }
        set {
            name = "longest"
            value = 0
        }
        set {
            name = "handed_days"
            value = 0
        }
        set {
            name = "handed_names"
            value = ""
        }
        for {
            over = range(0, 7)
            as = "d"
            set {
                name = "day_worked"
                value = 0
            }
            set {
                name = "day_count"
                value = 0
            }
            for {
                over = entries
                as = "e"
                if {
                    when = e.day == week_start + d && e.handed_in > 0
                    set {
                        name = "entry_worked"
                        value = 0
                    }
                    for {
                        over = e.lines
                        as = "l"
                        if {
                            when = l.component == "time_span" && l.start >= 0 && l.end >= 0
                            set {
                                name = "entry_worked"
                                value = entry_worked + (l.end - l.start + 1440) % 1440
                            }
                        }
                        if {
                            when = l.subtracts
                            set {
                                name = "entry_worked"
                                value = entry_worked - l.minutes
                            }
                        }
                    }
                    set {
                        name = "day_worked"
                        value = day_worked + max(entry_worked, 0)
                    }
                    set {
                        name = "day_count"
                        value = day_count + 1
                    }
                }
            }
            set {
                name = "days"
                value = append(days, { day = week_start + d, worked = day_worked, entries = day_count })
            }
            set {
                name = "week_worked"
                value = week_worked + day_worked
            }
            set {
                name = "longest"
                value = max(longest, day_worked)
            }
            if {
                when = day_count > 0
                set {
                    name = "handed_days"
                    value = handed_days + 1
                }
                set {
                    name = "handed_names"
                    value = handed_names == "" ? capitalize(lower(weekdays[d])) : handed_names + ", " + capitalize(lower(weekdays[d]))
                }
            }
        }
        set {
            name = "week_text"
            value = "${floor(week_worked / 60)}h ${pad("${week_worked % 60}", 2)}m"
        }
        set {
            name = "thursday"
            value = week_start + 3
        }
        set {
            name = "title_of"
            value = "Week ${floor((thursday - floor(date_millis(year(thursday * 86400000), 1, 1) / 86400000)) / 7) + 1} · ${day_of_month(week_start * 86400000)}${month(week_start * 86400000) == month((week_start + 6) * 86400000) ? "" : " " + months[month(week_start * 86400000) - 1]} – ${day_of_month((week_start + 6) * 86400000)} ${months[month((week_start + 6) * 86400000) - 1]}"
        }
        set {
            name = "week_title"
            value = title_of
        }
    }

    // Every week before this one with a handed-in entry, newest first: its first day and worked time.
    effect {
        keys = [entries]
        set {
            name = "weeks"
            value = []
        }
        for {
            over = reverse(sort_by(entries, "day"))
            as = "e"
            set {
                name = "start_of"
                value = e.day - weekday(e.day * 86400000) + 1
            }
            if {
                when = e.handed_in > 0 && start_of < this_week
                set {
                    name = "entry_worked"
                    value = 0
                }
                for {
                    over = e.lines
                    as = "l"
                    if {
                        when = l.component == "time_span" && l.start >= 0 && l.end >= 0
                        set {
                            name = "entry_worked"
                            value = entry_worked + (l.end - l.start + 1440) % 1440
                        }
                    }
                    if {
                        when = l.subtracts
                        set {
                            name = "entry_worked"
                            value = entry_worked - l.minutes
                        }
                    }
                }
                set {
                    name = "place"
                    value = find(weeks, "start", start_of)
                }
                if {
                    when = place < 0
                set {
                    name = "thursday"
                    value = start_of + 3
                }
                set {
                    name = "title_of"
                    value = "Week ${floor((thursday - floor(date_millis(year(thursday * 86400000), 1, 1) / 86400000)) / 7) + 1} · ${day_of_month(start_of * 86400000)}${month(start_of * 86400000) == month((start_of + 6) * 86400000) ? "" : " " + months[month(start_of * 86400000) - 1]} – ${day_of_month((start_of + 6) * 86400000)} ${months[month((start_of + 6) * 86400000) - 1]}"
                }
                    set {
                        name = "weeks"
                        value = append(weeks, { start = start_of, title = title_of, worked = max(entry_worked, 0) })
                    }
                    else {
                        set {
                            name = "weeks"
                            value = set_at(weeks, place, merge(weeks[place], { worked = weeks[place].worked + max(entry_worked, 0) }))
                        }
                    }
                }
            }
        }
    }

    box {
        fill_max_size = true
        background = "surface"
        box {
            fill_max_size = true
            gradient = ["${view == "history" ? "secondary" : "primary"}@0.55", "tertiary@0.35", "surface@0"]
            animate = fade
            blur = 90
        }
        surface {
            fill_max_size = true
            color = "transparent"
            content_color = "on_surface"
            lazy_column {
                name = "week"
                fill_max_size = true
                padding_start = 24
                padding_end = 24
                padding_top = 40
                padding_bottom = 48
                spaced_by = 32
                column {
                    key = "head"
                    spaced_by = 4
                    text {
                        value = week_start == this_week ? "${upper(week_title)} · SO FAR" : upper(week_title)
                        style = "label_small"
                        color = "on_surface_variant"
                    }
                    row {
                        for {
                            over = range(0, len(week_text))
                            as = "p"
                            animated_content {
                                key = substr(week_text, p, p + 1)
                                as = "shown"
                                enter = ["slide_up", "fade"]
                                exit = ["slide_up", "fade"]
                                animate = roll
                                text {
                                    value = shown
                                    style = "display_large"
                                }
                            }
                        }
                    }
                    text {
                        value = handed_days == 0 ? "Nothing handed in yet" : handed_days == 7 ? "Every day handed in" : "${handed_names} handed in"
                        style = "body_small"
                        color = "on_surface_variant"
                    }
                }
                segmented_row {
                    key = "views"
                    border_color = "transparent"
                    active_container_color = "secondary_container"
                    inactive_container_color = "surface_container_high"
                    segmented_button {
                        label = "Week"
                        selected = view == "week"
                        on_click {
                            set {
                                name = "view"
                                value = "week"
                            }
                            set {
                                name = "week_start"
                                value = this_week
                            }
                        }
                    }
                    segmented_button {
                        label = "History"
                        selected = view == "history"
                        on_click {
                            set {
                                name = "view"
                                value = "history"
                            }
                        }
                    }
                }
                if {
                    when = view == "week"
                    for {
                        over = days
                        as = "d"
                        column {
                            key = "${d.day}"
                            animate_item = true
                            spaced_by = 8
                            scale = pressed ? 0.97 : 1
                            animate = press
                            on_click {
                                navigate {
                                    screen = "timesheet/entries"
                                    b = "pick_day=${d.day}"
                                }
                            }
                            row {
                                fill_max_width = true
                                align = "center"
                                column {
                                    weight = 1
                                    text {
                                        value = d.day == today_day ? "Today" : d.day == today_day - 1 ? "Yesterday" : capitalize(lower(weekdays[weekday(d.day * 86400000) - 1]))
                                        style = "title_large"
                                        color = d.day > today_day ? "on_surface_variant" : "on_surface"
                                    }
                                    text {
                                        value = d.entries > 0 ? "${day_month(d.day * 86400000)} · handed in" : d.day > today_day ? "${day_month(d.day * 86400000)} · to come" : "${day_month(d.day * 86400000)} · not filled in, tap to fill"
                                        style = "body_small"
                                        color = d.entries == 0 && d.day <= today_day ? "primary" : "on_surface_variant"
                                    }
                                }
                                text {
                                    value = d.worked > 0 ? "${floor(d.worked / 60)}h ${pad("${d.worked % 60}", 2)}m" : "—"
                                    style = "display_small"
                                    color = d.worked > 0 ? "on_surface" : "on_surface_variant"
                                }
                            }
                            progress {
                                value = longest > 0 ? d.worked / longest : 0
                                fill_max_width = true
                            }
                        }
                    }
                    if {
                        when = handed_days == 7
                        button {
                            key = "hand_in_week"
                            label = "Hand in the week"
                            icon = "Send"
                            fill_max_width = true
                            height = 56
                        }
                    }
                    else {
                        if {
                            when = size(weeks) == 0
                            text {
                                key = "no_weeks"
                                value = "No earlier weeks yet."
                                style = "body_large"
                                color = "on_surface_variant"
                            }
                        }
                        for {
                            over = weeks
                            as = "w"
                            list_item {
                                key = "week ${w.start}"
                                color = "transparent"
                                headline = w.title
                                supporting = "${floor(w.worked / 60)}h ${pad("${w.worked % 60}", 2)}m"
                                trailing {
                                    icon {
                                        name = "KeyboardArrowRight"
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
