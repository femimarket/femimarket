screen "what_earliest_start" {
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
    state "day_names" {
        value = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    }
    state "meal_names" {
        value = ["morning", "lunch", "tea", "evening", "night"]
    }
    arg "id" {}
    arg "slot" {}

    state "rows" {
        value = []
    }
    state "index" {
        value = 0
    }
    state "answer" {
        value = 0
    }
    state "working" {
        value = false
    }

    load {
        keys = [id, slot]
        call {
            name = "care.list_slot"
            into = "rows"
            user_id = id
            ops = ["user_id_eq"]
        }
        set {
            name = "index"
            value = find_masked(rows, "availability", 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE, slot)
        }
        set {
            name = "answer"
            value = rows[index].earliest_start
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_earliest_start"
            subtitle = "Shift rules wizard"
            back = true
            tone = "primary_container"
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding = 24
            spaced_by = 24

            text {
                value = "What is the earliest this visit may start?"
                style = "headline_medium"
            }
            text {
                value = "The earliest time shift can start without notifying service user"
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                time_picker {
                    value = answer
                    on_change {
                        set {
                            name = "answer"
                            value = it
                        }
                    }
                }
                button {
                    label = "Next"
                    enabled = size(rows) > 0 && !working
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        call {
                            name = "care.patch_list_slot_earliest_start"
                            id = rows[index].id
                            earliest_start = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-latest-start"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
                outlined_button {
                    label = "No earliest"
                    enabled = !working
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        set {
                            name = "answer"
                            value = 0
                        }
                        call {
                            name = "care.patch_list_slot_earliest_start"
                            id = rows[index].id
                            earliest_start = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-latest-start"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
            }
            if {
                when = error != ""
                text {
                    value = error
                    color = "error"
                }
            }
        }
    }
}
