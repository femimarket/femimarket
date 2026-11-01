screen "is_care_needed_this_day" {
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
    arg "id" {}
    arg "slot" {}

    state "loaded" {
        value = false
    }
    state "needed" {
        value = false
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
        if {
            when = size(rows) != 35
            for {
                over = range(0, 35)
                as = "availability"
                parallel = true
                call {
                    name = "care.create_list_slot"
                    user_id = id
                    start_time = 0
                    end_time = 0
                    duration_mins = 0
                    earliest_start = 0
                    latest_start = 0
                    ideal_start = 0
                    permissioned_from = 0
                    permissioned_to = 0
                    weight = 0
                    max_late_mins = 0
                    max_early_leave_min = 0
                    staffs_early_leave_count = 0
                    staffs_required = 0
                    availability = availability + CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
                    slot_type = 1
                    gender = CARE_LIST_SLOT_GENDER_FEMALE
                }
            }
        }
        set {
            name = "needed"
            value = false
        }
        for {
            over = rows
            as = "row"
            if {
                when = masked(row.availability, CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE) == 0 && floor(row.availability / 5) == floor(slot / 5)
                set {
                    name = "needed"
                    value = true
                }
            }
        }
        set {
            name = "saved"
            value = needed ? "Yes" : "No"
        }
        set {
            name = "loaded"
            value = true
        }
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} - is_care_needed_this_day"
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
                value = "Does this person need care on ${day_names[floor((slot) / 5)]}s?"
                style = "headline_medium"
            }
            text {
                value = "Answering no leaves ${day_names[floor((slot) / 5)]}s with no visits at all, and the rota will not send anyone."
                style = "body_large"
            }
            if {
                when = loaded
                text {
                    value = "Saved answer: ${saved}"
                    style = "body_large"
                    color = "on_surface_variant"
                }
            }
            segmented_row {
                fill_max_width = true
                segmented_button {
                    selected = loaded && needed
                    label = "Yes"
                    enabled = !working
                    on_click {
                        navigate {
                            screen = "care/users/shift-wizard/is-care-needed-this-time"
                            a = id
                            b = "slot = ${slot}"
                        }
                    }
                }
                segmented_button {
                    selected = loaded && !needed
                    label = "No"
                    enabled = !working
                    on_click {
                        busy = "working"
                        call {
                            name = "care.list_slot"
                            into = "rows"
                            user_id = id
                            ops = ["user_id_eq"]
                        }
                        for {
                            over = range(0, 5)
                            as = "meal"
                            call {
                                name = "care.patch_list_slot_availability"
                                id = rows[find_masked(rows, "availability", 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE, slot + meal)].id
                                availability = slot + meal + CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
                            }
                        }
                        if {
                            when = floor(slot / 5) < 6
                            navigate {
                                screen = "care/users/shift-wizard/is-same-as-day-before"
                                a = id
                                b = "slot = ${slot + 5}"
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
