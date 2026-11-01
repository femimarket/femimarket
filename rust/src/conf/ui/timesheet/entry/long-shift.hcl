screen "timesheet_long_shift" {
    seed = "#6750A4"
    transition {
        enter = "slide_in_from_end"
        exit = "slide_out_to_start"
        pop_enter = "slide_in_from_start"
        pop_exit = "slide_out_to_end"
        millis = 600
    }
    state "draft" {
        value = { id = now(), date = today(), time_from = null, time_to = null, initials = "", postcode = "", live_in_care = false, long_shift_hours = 0, waking_night = false, sleep_in = false, standard_hours = 0, forty_five_mins = false, thirty_mins = false }
        local = true
        key = "ui.timesheet.draft"
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Long shift"
            back = true
        }
        column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = 720
            padding = 16
            spaced_by = 24
            row {
                fill_max_width = true
                align = "center"
                on_click {
                    set {
                        name = "draft"
                        value = put(draft, "long_shift_hours", draft.long_shift_hours > 0 ? 0 : 2)
                    }
                }
                text {
                    value = "Long shift worked"
                    style = "body_large"
                    weight = 1
                }
                switch {
                    checked = draft.long_shift_hours > 0
                }
            }
            if {
                when = draft.long_shift_hours > 0
                text {
                    value = "${floor(round(draft.long_shift_hours * 60) / 60)} hrs${round(draft.long_shift_hours * 60) % 60 > 0 ? " ${round(draft.long_shift_hours * 60) % 60} mins" : ""}"
                    style = "display_small"
                }
                column {
                    text {
                        value = "Hours"
                        style = "label_large"
                    }
                    slider {
                        value = floor(round(draft.long_shift_hours * 60) / 60)
                        min = 2
                        max = 24
                        steps = 21
                        description = "Hours"
                        on_change {
                            set {
                                name = "draft"
                                value = put(draft, "long_shift_hours", (round(it) * 60 + (round(it) >= 24 ? 0 : round(draft.long_shift_hours * 60) % 60)) / 60)
                            }
                        }
                    }
                }
                column {
                    text {
                        value = "Minutes"
                        style = "label_large"
                    }
                    slider {
                        value = round(draft.long_shift_hours * 60) % 60
                        min = 0
                        max = 59
                        enabled = floor(round(draft.long_shift_hours * 60) / 60) < 24
                        description = "Minutes"
                        on_change {
                            set {
                                name = "draft"
                                value = put(draft, "long_shift_hours", (floor(round(draft.long_shift_hours * 60) / 60) * 60 + round(it)) / 60)
                            }
                        }
                    }
                }
            }
        }
    }
}
