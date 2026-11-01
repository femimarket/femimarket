screen "what_gender" {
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
    state "gender_names" {
        value = ["Female", "Male"]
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
        value = CARE_LIST_SLOT_GENDER_FEMALE
    }
    state "expanded" {
        value = false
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
            value = rows[index].gender
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_gender"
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
                value = "Does the carer need to be male or female?"
                style = "headline_medium"
            }
            text {
                value = "Shift require strictly male, female or no requirements"
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                dropdown {
                    value = gender_names[answer]
                    expanded = expanded
                    fill_max_width = true
                    on_expand {
                        set {
                            name = "expanded"
                            value = it
                        }
                    }
                    item {
                        label = "No preference"
                        on_click {
                            set {
                                name = "answer"
                                value = CARE_LIST_SLOT_GENDER_FEMALE
                            }
                            set {
                                name = "expanded"
                                value = false
                            }
                        }
                    }
                    for {
                        over = [CARE_LIST_SLOT_GENDER_FEMALE, CARE_LIST_SLOT_GENDER_MALE]
                        as = "choice"
                        item {
                            label = gender_names[choice]
                            on_click {
                                set {
                                    name = "answer"
                                    value = choice
                                }
                                set {
                                    name = "expanded"
                                    value = false
                                }
                            }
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
                            name = "care.patch_list_slot_gender"
                            id = rows[index].id
                            gender = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-max-late-mins"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
                outlined_button {
                    label = "No preference"
                    enabled = !working
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        set {
                            name = "answer"
                            value = CARE_LIST_SLOT_GENDER_FEMALE
                        }
                        call {
                            name = "care.patch_list_slot_gender"
                            id = rows[index].id
                            gender = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-max-late-mins"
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
