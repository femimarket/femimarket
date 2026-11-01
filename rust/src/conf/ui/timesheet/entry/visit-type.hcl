screen "timesheet_visit_type" {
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
            title = "Visit type"
            back = true
        }
        lazy_column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = 720
            padding_start = 16
            padding_end = 16
            padding_top = 16
            padding_bottom = 16
            spaced_by = "segmented"
            segmented_list_item {
                checked = draft.live_in_care
                index = 0
                count = 7
                color = "surface_container"
                headline = "Live-in care"
                supporting = "8.58 hrs"
                trailing {
                    checkbox {
                        checked = draft.live_in_care
                    }
                }
                on_change {
                    set {
                        name = "draft"
                        value = put(draft, "live_in_care", it)
                    }
                }
            }
            segmented_list_item {
                index = 1
                count = 7
                color = "surface_container"
                headline = "Long shift"
                supporting = draft.long_shift_hours == 0 ? "Not worked" : "${floor(round(draft.long_shift_hours * 60) / 60)} hrs${round(draft.long_shift_hours * 60) % 60 > 0 ? " ${round(draft.long_shift_hours * 60) % 60} mins" : ""}"
                trailing {
                    icon {
                        name = "KeyboardArrowRight"
                    }
                }
                on_click {
                    navigate {
                        screen = "timesheet/entry/long-shift"
                    }
                }
            }
            segmented_list_item {
                checked = draft.waking_night
                index = 2
                count = 7
                color = "surface_container"
                headline = "Waking night"
                supporting = "9 hrs"
                trailing {
                    checkbox {
                        checked = draft.waking_night
                    }
                }
                on_change {
                    set {
                        name = "draft"
                        value = put(draft, "waking_night", it)
                    }
                }
            }
            segmented_list_item {
                checked = draft.sleep_in
                index = 3
                count = 7
                color = "surface_container"
                headline = "Sleep-in"
                supporting = "5 hrs"
                trailing {
                    checkbox {
                        checked = draft.sleep_in
                    }
                }
                on_change {
                    set {
                        name = "draft"
                        value = put(draft, "sleep_in", it)
                    }
                }
            }
            segmented_list_item {
                index = 4
                count = 7
                color = "surface_container"
                headline = "Standard hours"
                supporting = draft.standard_hours == 0 ? "Not worked" : "${draft.standard_hours} hr${draft.standard_hours > 1 ? "s" : ""}"
                trailing {
                    icon {
                        name = "KeyboardArrowRight"
                    }
                }
                on_click {
                    navigate {
                        screen = "timesheet/entry/standard-hours"
                    }
                }
            }
            segmented_list_item {
                checked = draft.forty_five_mins
                index = 5
                count = 7
                color = "surface_container"
                headline = "45 mins"
                supporting = "0.75 hrs"
                trailing {
                    checkbox {
                        checked = draft.forty_five_mins
                    }
                }
                on_change {
                    set {
                        name = "draft"
                        value = put(draft, "forty_five_mins", it)
                    }
                }
            }
            segmented_list_item {
                checked = draft.thirty_mins
                index = 6
                count = 7
                color = "surface_container"
                headline = "30 mins"
                supporting = "0.50 hrs"
                trailing {
                    checkbox {
                        checked = draft.thirty_mins
                    }
                }
                on_change {
                    set {
                        name = "draft"
                        value = put(draft, "thirty_mins", it)
                    }
                }
            }
        }
    }
}
