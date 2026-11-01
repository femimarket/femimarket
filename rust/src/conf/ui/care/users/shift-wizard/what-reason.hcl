screen "what_reason" {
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
        value = ""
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
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_reason"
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
                value = "Why is this changing?"
                style = "headline_medium"
            }
            text {
                value = "The reason saved against this shift, so the change can be accounted for later."
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                text_field {
                    value = answer
                    label = "up to 32 characters"
                    fill_max_width = true
                    on_change {
                        if {
                            when = len(it) <= 32
                            set {
                                name = "answer"
                                value = it
                            }
                        }
                    }
                }
                button {
                    label = "Next"
                    enabled = size(rows) > 0 && !working && answer != ""
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        call {
                            name = "care.create_list_doc"
                            user_id = me
                            b_id = rows[index].id
                            doc_type = CARE_LIST_DOC_DOC_TYPE_SLOT
                        }
                        if {
                            when = slot % 5 < 4
                            navigate {
                                screen = "care/users/shift-wizard/is-care-needed-this-time"
                                a = id
                                b = "slot = ${slot + 1}"
                            }
                            else {
                                if {
                                    when = floor(slot / 5) < 6
                                    navigate {
                                        screen = "care/users/shift-wizard/is-same-as-day-before"
                                        a = id
                                        b = "slot = ${slot + 1}"
                                    }
                                    else {
                                        navigate {
                                            screen = "care/users/availability"
                                            a = id
                                        }
                                    }
                                }
                            }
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
