screen "carer_jobs_shifts" {
    transition {
        enter = "slide_in_from_end"
        exit = "slide_out_to_start"
        pop_enter = "slide_in_from_start"
        pop_exit = "slide_out_to_end"
        millis = 600
    }
    load {
        login {
        }
    }
    seed = "#00897B"
    state "rate" {
        value = 13
    }
    state "trained" {
        value = ["Medication"]
    }
    state "offered" {
        value = [{ id = "s01", kind = "Morning call", start = "07:00", end = "07:45", minutes = 45, carers = 2, postcode = "TW15 1RB", town = "Ashford", travel = 12, needs = [] }, { id = "s02", kind = "Morning call", start = "08:00", end = "08:45", minutes = 45, carers = 1, postcode = "TW17 8TB", town = "Shepperton", travel = 18, needs = [] }, { id = "s03", kind = "Morning double", start = "08:00", end = "10:00", minutes = 120, carers = 2, postcode = "TW15 3DB", town = "Ashford", travel = 12, needs = ["Hoist"] }, { id = "s04", kind = "Long shift", start = "08:00", end = "13:00", minutes = 300, carers = 1, postcode = "KT13 8BX", town = "Weybridge", travel = 34, needs = ["Dementia"] }, { id = "s05", kind = "Lunch call", start = "12:30", end = "13:00", minutes = 30, carers = 2, postcode = "TW15 1RB", town = "Ashford", travel = 12, needs = [] }, { id = "s06", kind = "Lunch call", start = "13:00", end = "14:00", minutes = 60, carers = 1, postcode = "TW18 4QB", town = "Staines", travel = 21, needs = ["Medication"] }, { id = "s07", kind = "Tea call", start = "15:30", end = "16:00", minutes = 30, carers = 2, postcode = "TW17 8EB", town = "Shepperton", travel = 19, needs = ["Hoist"] }, { id = "s08", kind = "Evening call", start = "17:30", end = "18:30", minutes = 60, carers = 2, postcode = "TW15 3DB", town = "Ashford", travel = 12, needs = [] }, { id = "s09", kind = "Evening call", start = "19:30", end = "20:00", minutes = 30, carers = 1, postcode = "TW15 1RB", town = "Ashford", travel = 12, needs = ["PEG feeding"] }]
    }
    state "shown" {
        value = []
    }
    state "chosen" {
        value = []
    }
    state "picked_count" {
        value = 0
    }
    state "minutes" {
        value = 0
    }
    state "claims" {
        value = []
    }

    load {
        set {
            name = "shown"
            value = []
        }
        for {
            over = offered
            as = "s"
            set {
                name = "unmet"
                value = 0
            }
            for {
                over = s.needs
                as = "need"
                if {
                    when = !contains(trained, need)
                    set {
                        name = "unmet"
                        value = unmet + 1
                    }
                }
            }
            set {
                name = "shown"
                value = append(shown, put(s, "unmet", unmet))
            }
        }
    }

    column {
        fill_max_size = true
        background = "surface"
        scroll = "vertical"
        wrap_content_width = "center"
        width_in_max = "expanded"
        fill_max_width = true
        padding = 24
        spaced_by = 10

        text {
            value = "Your shifts"
            style = "headline_medium"
        }
        text {
            value = "${size(offered)} inside the hours you set, sorted by how far they are from you. £${rate} an hour on every one. Your first is with a coordinator."
            style = "body_large"
            color = "on_surface_variant"
        }
        flow_row {
            fill_max_width = true
            margin_top = 6
            for {
                over = shown
                as = "s"
                surface {
                    margin = 4
                    width = 264
                    shape = "rounded:12"
                    color = contains(chosen, s.id) ? "primary_container" : "surface_container_low"
                    on_click {
                        set {
                            name = "chosen"
                            value = contains(chosen, s.id) ? remove(chosen, s.id) : append(chosen, s.id)
                        }
                        set {
                            name = "minutes"
                            value = 0
                        }
                        set {
                            name = "picked_count"
                            value = 0
                        }
                        set {
                            name = "claims"
                            value = []
                        }
                        for {
                            over = shown
                            as = "o"
                            if {
                                when = contains(chosen, o.id)
                                set {
                                    name = "minutes"
                                    value = minutes + o.minutes
                                }
                                set {
                                    name = "picked_count"
                                    value = picked_count + 1
                                }
                                for {
                                    over = o.needs
                                    as = "need"
                                    if {
                                        when = !contains(trained, need) && !contains(claims, need)
                                        set {
                                            name = "claims"
                                            value = append(claims, need)
                                        }
                                    }
                                }
                            }
                        }
                    }
                    column {
                        padding = 14
                        spaced_by = 5
                        row {
                            fill_max_width = true
                            arrangement = "space_between"
                            text {
                                value = s.kind
                                style = "title_small"
                                font_weight = "semibold"
                            }
                            text {
                                value = "£${floor(floor(s.minutes * rate * 100 / 60) / 100)}.${pad(floor(s.minutes * rate * 100 / 60) % 100, 2)}"
                                style = "title_small"
                                color = "primary"
                                font_weight = "semibold"
                            }
                        }
                        text {
                            value = "${s.start} – ${s.end} · ${s.minutes < 60 ? "${s.minutes} min" : s.minutes % 60 == 0 ? "${floor(s.minutes / 60)}h" : "${floor(s.minutes / 60)}h ${s.minutes % 60}m"}"
                            style = "body_medium"
                        }
                        text {
                            value = "${s.postcode} · ${s.town} · ${s.travel} min away"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                        if {
                            when = size(s.needs) > 0
                            row {
                                spaced_by = 4
                                for {
                                    over = s.needs
                                    as = "need"
                                    text {
                                        value = need
                                        style = "body_small"
                                        color = contains(trained, need) ? "primary" : "on_surface_variant"
                                        shape = "rounded:999"
                                        background = contains(trained, need) ? "primary_container" : "surface_container_highest"
                                        padding_horizontal = 8
                                        padding_vertical = 2
                                    }
                                }
                            }
                        }
                        row {
                            fill_max_width = true
                            margin_top = 2
                            arrangement = "space_between"
                            align = "center"
                            text {
                                value = s.carers > 1 ? "Two carers" : "On your own"
                                style = "body_small"
                                color = "on_surface_variant"
                            }
                            text {
                                value = contains(chosen, s.id) ? "Chosen" : "I want this"
                                style = "label_large"
                                color = "primary"
                                font_weight = "semibold"
                            }
                        }
                        if {
                            when = s.unmet > 0 && contains(chosen, s.id)
                            box {
                                fill_max_width = true
                                height = 1
                                background = "outline_variant"
                            }
                            text {
                                value = "Checked at assessment"
                                style = "body_small"
                                color = "on_surface_variant"
                            }
                        }
                    }
                }
            }
        }
        surface {
            fill_max_width = true
            margin_top = 14
            shape = "rounded:12"
            color = "surface_container_low"
            column {
                padding = 16
                spaced_by = 6
                text {
                    value = picked_count == 0 ? "Nothing chosen yet" : "${picked_count} shifts you want · ${minutes < 60 ? "${minutes} min" : minutes % 60 == 0 ? "${floor(minutes / 60)}h" : "${floor(minutes / 60)}h ${minutes % 60}m"} · £${floor(floor(minutes * rate * 100 / 60) / 100)}.${pad(floor(minutes * rate * 100 / 60) % 100, 2)} a week"
                    style = "title_medium"
                    color = picked_count == 0 ? "on_surface_variant" : "primary"
                    font_weight = "semibold"
                }
                if {
                    when = size(claims) > 0
                    text {
                        value = "We will check you are signed off for ${join(claims, ", ")} at your assessment."
                        style = "body_medium"
                    }
                }
                button {
                    label = "Continue with these"
                    enabled = picked_count > 0
                    margin_top = 4
                    on_click {
                        navigate {
                            screen = "care/jobs/experience"
                        }
                    }
                }
            }
        }
        text {
            value = "Ten minutes of paperwork here and you are booked in. The first time you meet us is your assessment."
            style = "body_small"
            color = "on_surface_variant"
            margin_bottom = 20
        }
    }
}
