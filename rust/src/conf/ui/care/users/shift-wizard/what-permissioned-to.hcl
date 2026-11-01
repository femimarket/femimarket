screen "what_permissioned_to" {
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
            value = rows[index].permissioned_to
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_permissioned_to"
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
                value = "What is the latest this visit can be moved to?"
                style = "headline_medium"
            }
            text {
                value = "Moving the shift later than its latest start requires notifying the service user. This is the latest it can be moved to at all."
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
                            name = "care.patch_list_slot_permissioned_to"
                            id = rows[index].id
                            permissioned_to = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-weight"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
                outlined_button {
                    label = "No latest"
                    enabled = !working
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        set {
                            name = "answer"
                            value = 0
                        }
                        call {
                            name = "care.patch_list_slot_permissioned_to"
                            id = rows[index].id
                            permissioned_to = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-weight"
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
