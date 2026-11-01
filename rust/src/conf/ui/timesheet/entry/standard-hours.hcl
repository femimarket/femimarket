screen "timesheet_standard_hours" {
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
            title = "Standard hours"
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
                        value = put(draft, "standard_hours", draft.standard_hours > 0 ? 0 : 1)
                    }
                }
                text {
                    value = "Standard hours worked"
                    style = "body_large"
                    weight = 1
                }
                switch {
                    checked = draft.standard_hours > 0
                }
            }
            if {
                when = draft.standard_hours > 0
                text {
                    value = "${draft.standard_hours} hr${draft.standard_hours > 1 ? "s" : ""}"
                    style = "display_small"
                }
                column {
                    text {
                        value = "Hours"
                        style = "label_large"
                    }
                    slider {
                        value = draft.standard_hours
                        min = 1
                        max = 24
                        steps = 22
                        description = "Hours"
                        on_change {
                            set {
                                name = "draft"
                                value = put(draft, "standard_hours", round(it))
                            }
                        }
                    }
                }
            }
        }
    }
}
