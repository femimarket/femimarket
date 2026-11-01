screen "what_slot_type" {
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
    state "slot_type_names" {
        value = ["Breakfast30", "Breakfast45", "Breakfast60", "Lunch30", "Lunch45", "Lunch60", "Tea30", "Tea45", "Tea60", "Bedtime30", "Bedtime45", "Bedtime60", "LongHours", "WakingNight", "LiveIn"]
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
        value = 1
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
            value = rows[index].slot_type
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - what_slot_type"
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
                value = "What kind of visit is this?"
                style = "headline_medium"
            }
            text {
                value = "The named kind of visit this is."
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                dropdown {
                    value = slot_type_names[answer]
                    expanded = expanded
                    fill_max_width = true
                    on_expand {
                        set {
                            name = "expanded"
                            value = it
                        }
                    }
                    item {
                        label = "Not sure"
                        on_click {
                            set {
                                name = "answer"
                                value = 1
                            }
                            set {
                                name = "expanded"
                                value = false
                            }
                        }
                    }
                    for {
                        over = [CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30, CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45, CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60, CARE_LIST_SLOT_SLOT_TYPE_LUNCH30, CARE_LIST_SLOT_SLOT_TYPE_LUNCH45, CARE_LIST_SLOT_SLOT_TYPE_LUNCH60, CARE_LIST_SLOT_SLOT_TYPE_TEA30, CARE_LIST_SLOT_SLOT_TYPE_TEA45, CARE_LIST_SLOT_SLOT_TYPE_TEA60, CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30, CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45, CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60, CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS, CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT, CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN]
                        as = "choice"
                        item {
                            label = slot_type_names[choice]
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
                            name = "care.patch_list_slot_slot_type"
                            id = rows[index].id
                            slot_type = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-ideal-start"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
                outlined_button {
                    label = "Not sure"
                    enabled = !working
                    fill_max_width = true
                    on_click {
                        busy = "working"
                        set {
                            name = "answer"
                            value = 1
                        }
                        call {
                            name = "care.patch_list_slot_slot_type"
                            id = rows[index].id
                            slot_type = answer
                        }
                        navigate {
                            screen = "care/users/shift-wizard/what-ideal-start"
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
