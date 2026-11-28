// The entries screen: a day's entries, read from the entries on this phone, newest first. Tap one to open it on Today,
// or start a new one.
screen "timesheet_entries" {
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
    // The day, days since 1970, given by the summary.
    state "pick_day" {
        value = ""
    }
    state "day" {
        value = 0
    }
    state "today_day" {
        value = 0
    }
    state "weekdays" {
        value = ["MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY"]
    }
    // The day's entries the person changed, newest first, each { made, start, end, worked, handed_in }; and the day's
    // worked time.
    state "rows" {
        value = []
    }
    state "day_worked" {
        value = 0
    }
    state "day_text" {
        value = ""
    }
    // Working values of the step below.
    state "entry_worked" {
        value = 0
    }
    state "entry_start" {
        value = -1
    }
    state "entry_end" {
        value = -1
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
    }

    // Each entry's first start, last end and worked time: every Time span from start to end (an end before the start
    // is the next morning), less every length taken off.
    effect {
        keys = [entries, day]
        set {
            name = "rows"
            value = []
        }
        set {
            name = "day_worked"
            value = 0
        }
        for {
            over = reverse(sort_by(entries, "made"))
            as = "e"
            if {
                when = e.day == day && e.touched
                set {
                    name = "entry_worked"
                    value = 0
                }
                set {
                    name = "entry_start"
                    value = -1
                }
                set {
                    name = "entry_end"
                    value = -1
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
                        set {
                            name = "entry_start"
                            value = entry_start < 0 ? l.start : min(entry_start, l.start)
                        }
                        set {
                            name = "entry_end"
                            value = max(entry_end, l.end)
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
                    name = "rows"
                    value = append(rows, { made = e.made, start = entry_start, end = entry_end, worked = max(entry_worked, 0), handed_in = e.handed_in })
                }
                set {
                    name = "day_worked"
                    value = day_worked + max(entry_worked, 0)
                }
            }
        }
        set {
            name = "day_text"
            value = size(rows) == 1 ? "${floor(day_worked / 60)}h ${pad("${day_worked % 60}", 2)}m worked · 1 entry" : "${floor(day_worked / 60)}h ${pad("${day_worked % 60}", 2)}m worked · ${size(rows)} entries"
        }
    }

    box {
        fill_max_size = true
        background = "surface"
        box {
            fill_max_size = true
            gradient = ["primary@0.55", "tertiary@0.35", "surface@0"]
            animate = fade
            blur = 90
        }
        scaffold {
            color = "transparent"
            surface {
                fill_max_size = true
                color = "transparent"
                content_color = "on_surface"
                lazy_column {
                    name = "rows"
                    fill_max_size = true
                    padding_start = 24
                    padding_end = 24
                    padding_top = 40
                    padding_bottom = 48
                    spaced_by = 8
                    column {
                        key = "head"
                        spaced_by = 4
                        padding_bottom = 20
                        row {
                            fill_max_width = true
                            align = "center"
                            text {
                                weight = 1
                                value = upper(day_month(day * 86400000))
                                style = "label_small"
                                color = "on_surface_variant"
                            }
                        }
                        text {
                            value = day == today_day ? "Today" : day == today_day - 1 ? "Yesterday" : capitalize(lower(weekdays[weekday(day * 86400000) - 1]))
                            style = "display_large"
                        }
                        row {
                            for {
                                over = range(0, len(day_text))
                                as = "p"
                                animated_content {
                                    key = substr(day_text, p, p + 1)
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
                    }
                    if {
                        when = size(rows) == 0
                        text {
                            key = "none"
                            value = day > today_day ? "This day is still to come." : "No entries yet."
                            style = "body_large"
                            color = "on_surface_variant"
                        }
                    }
                    for {
                        over = rows
                        as = "e"
                        list_item {
                            key = "${e.made}"
                            animate_item = true
                            color = "transparent"
                            headline = e.start >= 0 && e.end >= 0 ? "${clock_minutes(e.start)}–${clock_minutes(e.end)}" : "No times yet"
                            supporting = e.handed_in > 0 ? "${floor(e.worked / 60)}h ${pad("${e.worked % 60}", 2)}m · handed in at ${clock(e.handed_in)}" : "${floor(e.worked / 60)}h ${pad("${e.worked % 60}", 2)}m · open"
                            leading {
                                icon {
                                    name = e.handed_in > 0 ? "Check" : "Edit"
                                    tint = "primary"
                                }
                            }
                            scale = pressed ? 0.97 : 1
                            animate = press
                            on_click {
                                navigate {
                                    screen = "timesheet"
                                    b = "pick_day=${day}&pick_made=${e.made}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
