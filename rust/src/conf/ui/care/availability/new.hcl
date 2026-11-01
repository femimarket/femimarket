screen "carer_availability_new" {
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    load {
        login {
        }
    }
    seed = "#00897B"
    state "published_through" {
        value = 1787616000000
    }
    state "start" {
        value = null
    }
    state "end" {
        value = null
    }
    state "last_handled" {
        value = null
    }
    state "span" {
        value = "Pick your first day"
    }
    state "from_minutes" {
        value = 360
    }
    state "until_minutes" {
        value = 1200
    }
    state "editing_start" {
        value = false
    }
    state "editing_end" {
        value = false
    }
    state "note" {
        value = ""
    }
    state "entries" {
        value = []
    }

    surface {
        color = "surface"
        fill_max_size = true
        column {
            fill_max_size = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true

            text {
                value = "New availability"
                style = "headline_medium"
                padding = 24
            }
            date_picker {
                display = published_through
                min = published_through
                plain = true
                fill_max_width = true
                on_change {
                    if {
                        when = it != null && it != last_handled
                        set {
                            name = "last_handled"
                            value = it
                        }
                        if {
                            when = start == null
                            set {
                                name = "start"
                                value = it
                            }
                            else {
                                if {
                                    when = end == null
                                    set {
                                        name = "end"
                                        value = max(start, it)
                                    }
                                    set {
                                        name = "start"
                                        value = min(start, it)
                                    }
                                    else {
                                        set {
                                            name = "start"
                                            value = it
                                        }
                                        set {
                                            name = "end"
                                            value = null
                                        }
                                    }
                                }
                            }
                        }
                        set {
                            name = "span"
                            value = start == null ? "Pick your first day" : end == null ? "${day_month(start)} - pick your last day" : "${day_month(start)} - ${day_month(end)}"
                        }
                    }
                }
            }
            column {
                fill_max_width = true
                padding = 24
                spaced_by = 10

                text {
                    value = span
                    style = "title_medium"
                }
                outlined_button {
                    label = "From ${clock_minutes(from_minutes)}"
                    fill_max_width = true
                    on_click {
                        set {
                            name = "editing_start"
                            value = true
                        }
                    }
                }
                outlined_button {
                    label = "Until ${clock_minutes(until_minutes)}"
                    fill_max_width = true
                    on_click {
                        set {
                            name = "editing_end"
                            value = true
                        }
                    }
                }
                text_field {
                    value = note
                    label = "Note"
                    single_line = true
                    fill_max_width = true
                    on_change {
                        set {
                            name = "note"
                            value = it
                        }
                    }
                }
                button {
                    label = "Send for approval"
                    enabled = start != null && end != null
                    on_click {
                        set {
                            name = "entries"
                            value = append(entries, { span = "${day_month(start)} - ${day_month(end)}", window = "${clock_minutes(from_minutes)} - ${clock_minutes(until_minutes)}", note = note, approved = false })
                        }
                        back {}
                    }
                }
            }
        }
    }
    time_picker_dialog {
        visible = editing_start
        title = "From"
        confirm_label = "Done"
        on_dismiss {
            set {
                name = "editing_start"
                value = false
            }
        }
        on_confirm {
            set {
                name = "editing_start"
                value = false
            }
        }
        time_picker {
            value = from_minutes
            on_change {
                set {
                    name = "from_minutes"
                    value = it
                }
            }
        }
    }
    time_picker_dialog {
        visible = editing_end
        title = "Until"
        confirm_label = "Done"
        on_dismiss {
            set {
                name = "editing_end"
                value = false
            }
        }
        on_confirm {
            set {
                name = "editing_end"
                value = false
            }
        }
        time_picker {
            value = until_minutes
            on_change {
                set {
                    name = "until_minutes"
                    value = it
                }
            }
        }
    }
}
