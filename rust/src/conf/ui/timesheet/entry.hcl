screen "timesheet_entry" {
    seed = "#6750A4"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    arg "id" {}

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
        value = { id = now(), date = today(), time_from = null, time_to = null, initials = "", postcode = "", live_in_care = false, long_shift_hours = 0, waking_night = false, sleep_in = false, standard_hours = 0, forty_five_mins = false, thirty_mins = false }
        local = true
        key = "ui.timesheet.draft"
    }
    state "total" {
        value = 0
    }
    state "names" {
        value = []
    }
    state "tried" {
        value = false
    }
    state "picker" {
        value = ""
    }
    state "time_edit" {
        value = 540
    }
    state "deleting" {
        value = false
    }

    effect {
        keys = [draft]
        set {
            name = "total"
            value = (draft.live_in_care ? 8.58 : 0) + draft.long_shift_hours + (draft.waking_night ? 9 : 0) + (draft.sleep_in ? 5 : 0) + draft.standard_hours + (draft.forty_five_mins ? 0.75 : 0) + (draft.thirty_mins ? 0.5 : 0)
        }
        set {
            name = "names"
            value = []
        }
        if {
            when = draft.live_in_care
            set {
                name = "names"
                value = append(names, "Live-in care")
            }
        }
        if {
            when = draft.long_shift_hours > 0
            set {
                name = "names"
                value = append(names, "Long shift ${floor(round(draft.long_shift_hours * 60) / 60)} hrs${round(draft.long_shift_hours * 60) % 60 > 0 ? " ${round(draft.long_shift_hours * 60) % 60} mins" : ""}")
            }
        }
        if {
            when = draft.waking_night
            set {
                name = "names"
                value = append(names, "Waking night")
            }
        }
        if {
            when = draft.sleep_in
            set {
                name = "names"
                value = append(names, "Sleep-in")
            }
        }
        if {
            when = draft.standard_hours > 0
            set {
                name = "names"
                value = append(names, "Standard ${draft.standard_hours} hr${draft.standard_hours > 1 ? "s" : ""}")
            }
        }
        if {
            when = draft.forty_five_mins
            set {
                name = "names"
                value = append(names, "45 mins")
            }
        }
        if {
            when = draft.thirty_mins
            set {
                name = "names"
                value = append(names, "30 mins")
            }
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = id == 0 ? "New entry" : "Edit entry"
            back = true
            back_icon = "Close"
            back_description = "Close"
            actions {
                if {
                    when = id != 0
                    icon_button {
                        icon = "Delete"
                        description = "Delete entry"
                        on_click {
                            set {
                                name = "deleting"
                                value = true
                            }
                        }
                    }
                }
                text_button {
                    label = "Save"
                    on_click {
                        set {
                            name = "tried"
                            value = true
                        }
                        if {
                            when = draft.time_from != null && draft.time_to != null && !blank(draft.initials) && !blank(draft.postcode) && total > 0
                            set {
                                name = "entries"
                                value = id == 0 ? append(entries, draft) : set_at(entries, find(entries, "id", id), draft)
                            }
                            back {}
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = 720
            padding = 16
            spaced_by = 16
            text_field {
                value = "${day_names[weekday(draft.date) - 1]} ${day_of_month(draft.date)} ${month_names[month(draft.date) - 1]} ${year(draft.date)}"
                read_only = true
                label = "Date"
                fill_max_width = true
                trailing {
                    icon_button {
                        icon = "CalendarMonth"
                        description = "Pick date"
                        on_click {
                            set {
                                name = "picker"
                                value = "date"
                            }
                        }
                    }
                }
                on_click {
                    set {
                        name = "picker"
                        value = "date"
                    }
                }
            }
            row {
                fill_max_width = true
                spaced_by = 16
                text_field {
                    value = draft.time_from == null ? "" : clock_minutes(draft.time_from)
                    read_only = true
                    label = "Start"
                    weight = 1
                    error = tried && draft.time_from == null
                    supporting = tried && draft.time_from == null ? "Start time is required" : null
                    trailing {
                        icon_button {
                            icon = "Schedule"
                            description = "Pick start time"
                            on_click {
                                set {
                                    name = "time_edit"
                                    value = draft.time_from == null ? 540 : draft.time_from
                                }
                                set {
                                    name = "picker"
                                    value = "start"
                                }
                            }
                        }
                    }
                    on_click {
                        set {
                            name = "time_edit"
                            value = draft.time_from == null ? 540 : draft.time_from
                        }
                        set {
                            name = "picker"
                            value = "start"
                        }
                    }
                }
                text_field {
                    value = draft.time_to == null ? "" : clock_minutes(draft.time_to)
                    read_only = true
                    label = "End"
                    weight = 1
                    error = tried && draft.time_to == null
                    supporting = tried && draft.time_to == null ? "End time is required" : null
                    trailing {
                        icon_button {
                            icon = "Schedule"
                            description = "Pick end time"
                            on_click {
                                set {
                                    name = "time_edit"
                                    value = draft.time_to == null ? 540 : draft.time_to
                                }
                                set {
                                    name = "picker"
                                    value = "end"
                                }
                            }
                        }
                    }
                    on_click {
                        set {
                            name = "time_edit"
                            value = draft.time_to == null ? 540 : draft.time_to
                        }
                        set {
                            name = "picker"
                            value = "end"
                        }
                    }
                }
            }
            row {
                fill_max_width = true
                spaced_by = 16
                text_field {
                    value = draft.initials
                    label = "Initials"
                    single_line = true
                    weight = 1
                    error = tried && blank(draft.initials)
                    supporting = tried && blank(draft.initials) ? "Service User Initials are required" : null
                    on_change {
                        set {
                            name = "draft"
                            value = put(draft, "initials", upper(it))
                        }
                    }
                }
                text_field {
                    value = draft.postcode
                    label = "Postcode"
                    single_line = true
                    weight = 1
                    error = tried && blank(draft.postcode)
                    supporting = tried && blank(draft.postcode) ? "Service User Post Code is required" : null
                    on_change {
                        set {
                            name = "draft"
                            value = put(draft, "postcode", upper(it))
                        }
                    }
                }
            }
            text_field {
                value = total == 0 ? "" : join(names, ", ")
                read_only = true
                label = "Visit type"
                fill_max_width = true
                error = tried && total == 0
                supporting = tried && total == 0 ? "At least one visit type must be selected" : "${floor(round(total * 100) / 100)}.${pad(round(total * 100) % 100, 2)} hrs"
                trailing {
                    icon_button {
                        icon = "KeyboardArrowRight"
                        description = "Choose visit type"
                        on_click {
                            navigate {
                                screen = "timesheet/entry/visit-type"
                            }
                        }
                    }
                }
                on_click {
                    navigate {
                        screen = "timesheet/entry/visit-type"
                    }
                }
            }
        }
    }

    date_picker_dialog {
        visible = picker == "date"
        value = draft.date
        title = "Date"
        on_dismiss {
            set {
                name = "picker"
                value = ""
            }
        }
        on_confirm {
            set {
                name = "draft"
                value = put(draft, "date", it)
            }
            set {
                name = "picker"
                value = ""
            }
        }
    }

    alert_dialog {
        visible = picker == "start" || picker == "end"
        title = picker == "start" ? "Start time" : "End time"
        on_dismiss {
            set {
                name = "picker"
                value = ""
            }
        }
        content {
            time_picker {
                value = time_edit
                input = true
                on_change {
                    set {
                        name = "time_edit"
                        value = it
                    }
                }
            }
        }
        confirm {
            text_button {
                label = "OK"
                on_click {
                    set {
                        name = "draft"
                        value = put(draft, picker == "start" ? "time_from" : "time_to", time_edit)
                    }
                    set {
                        name = "picker"
                        value = ""
                    }
                }
            }
        }
        dismiss {
            text_button {
                label = "Cancel"
                on_click {
                    set {
                        name = "picker"
                        value = ""
                    }
                }
            }
        }
    }

    alert_dialog {
        visible = deleting
        title = "Delete entry?"
        text = "This action cannot be undone. This will permanently delete the timesheet entry."
        on_dismiss {
            set {
                name = "deleting"
                value = false
            }
        }
        confirm {
            text_button {
                label = "Delete"
                on_click {
                    set {
                        name = "entries"
                        value = remove_at(entries, find(entries, "id", id))
                    }
                    set {
                        name = "deleting"
                        value = false
                    }
                    back {}
                }
            }
        }
        dismiss {
            text_button {
                label = "Cancel"
                on_click {
                    set {
                        name = "deleting"
                        value = false
                    }
                }
            }
        }
    }
}
