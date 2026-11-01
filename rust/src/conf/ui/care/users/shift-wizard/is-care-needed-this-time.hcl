screen "is_care_needed_this_time" {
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
    state "saved" {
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
            name = "saved"
            value = masked(rows[index].availability, CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE) == 0 ? "Yes" : "No"
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} ${meal_names[(slot) % 5]} - is_care_needed_this_time"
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
                value = "Does this person need a ${meal_names[(slot) % 5]} visit on ${day_names[floor((slot) / 5)]}s?"
                style = "headline_medium"
            }
            text {
                value = "Answering yes ticks this slot, and the next fourteen questions set the rules the rota has to honour when it fills it."
                style = "body_large"
            }
            if {
                when = size(rows) > 0
                text {
                    value = "Saved answer: ${saved}"
                    style = "body_large"
                    color = "on_surface_variant"
                }
            }
            if {
                when = size(rows) > 0
                segmented_row {
                    fill_max_width = true
                    segmented_button {
                        selected = saved == "Yes"
                        label = "Yes"
                        enabled = !working
                        on_click {
                            busy = "working"
                            call {
                                name = "care.patch_list_slot_availability"
                                id = rows[index].id
                                availability = slot
                            }
                            navigate {
                                screen = "care/users/shift-wizard/what-slot-type"
                                a = id
                                b = "slot = ${slot}"
                            }
                        }
                    }
                    segmented_button {
                        selected = saved == "No"
                        label = "No"
                        enabled = !working
                        on_click {
                            busy = "working"
                            call {
                                name = "care.patch_list_slot_availability"
                                id = rows[index].id
                                availability = slot + CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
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
