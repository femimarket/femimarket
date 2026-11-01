screen "what_max_late_mins" {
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
        set {
            name = "answer"
            value = "${rows[index].max_late_mins}"
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_max_late_mins"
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
                value = "How late may a carer arrive?"
                style = "headline_medium"
            }
            text {
                value = "Maximum minutes staff can arrive late to shift"
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                text_field {
                    value = answer
                    label = "minutes, leave blank for not set"
                    keyboard = "number"
                    fill_max_width = true
                    on_change {
                        set {
                            name = "answer"
                            value = digits(it)
                        }
                    }
                }
                button {
                    label = "Next"
                    enabled = size(rows) > 0 && !working && number(answer) != null
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        call {
                            name = "care.patch_list_slot_max_late_mins"
                            id = rows[index].id
                            max_late_mins = number(answer)
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-max-early-leave-min"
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
