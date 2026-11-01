screen "is_same_as_day_before" {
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

    state "working" {
        value = false
    }

    scaffold {
        top_app_bar {
            title = "${day_names[floor((slot) / 5)]} - is_same_as_day_before"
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
                value = "Are ${day_names[floor((slot) / 5)]}s the same as ${day_names[floor((slot - 5) / 5)]}s?"
                style = "headline_medium"
            }
            text {
                value = "Answering yes gives ${day_names[floor((slot) / 5)]}s the same five visits, with the same rules, as ${day_names[floor((slot - 5) / 5)]}s."
                style = "body_large"
            }
            button {
                label = "Yes, the same as ${day_names[floor((slot - 5) / 5)]}"
                enabled = !working
                fill_max_width = true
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
                        set {
                            name = "from"
                            value = rows[find_masked(rows, "availability", 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE, slot - 5 + meal)]
                        }
                        set {
                            name = "into"
                            value = rows[find_masked(rows, "availability", 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE, slot + meal)]
                        }
                        call {
                            name = "care.patch_list_slot_availability"
                            id = into.id
                            availability = slot + meal + masked(from.availability, CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)
                        }
                        call {
                            name = "care.patch_list_slot_slot_type"
                            id = into.id
                            slot_type = from.slot_type
                        }
                        call {
                            name = "care.patch_list_slot_earliest_start"
                            id = into.id
                            earliest_start = from.earliest_start
                        }
                        call {
                            name = "care.patch_list_slot_latest_start"
                            id = into.id
                            latest_start = from.latest_start
                        }
                        call {
                            name = "care.patch_list_slot_ideal_start"
                            id = into.id
                            ideal_start = from.ideal_start
                        }
                        call {
                            name = "care.patch_list_slot_permissioned_from"
                            id = into.id
                            permissioned_from = from.permissioned_from
                        }
                        call {
                            name = "care.patch_list_slot_permissioned_to"
                            id = into.id
                            permissioned_to = from.permissioned_to
                        }
                        call {
                            name = "care.patch_list_slot_duration_mins"
                            id = into.id
                            duration_mins = from.duration_mins
                        }
                        call {
                            name = "care.patch_list_slot_max_late_mins"
                            id = into.id
                            max_late_mins = from.max_late_mins
                        }
                        call {
                            name = "care.patch_list_slot_weight"
                            id = into.id
                            weight = from.weight
                        }
                        call {
                            name = "care.patch_list_slot_max_early_leave_min"
                            id = into.id
                            max_early_leave_min = from.max_early_leave_min
                        }
                        call {
                            name = "care.patch_list_slot_staffs_early_leave_count"
                            id = into.id
                            staffs_early_leave_count = from.staffs_early_leave_count
                        }
                        call {
                            name = "care.patch_list_slot_gender"
                            id = into.id
                            gender = from.gender
                        }
                        call {
                            name = "care.patch_list_slot_staffs_required"
                            id = into.id
                            staffs_required = from.staffs_required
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
            outlined_button {
                label = "No"
                enabled = !working
                fill_max_width = true
                on_click {
                    navigate {
                        screen = "care/users/shift-wizard/is-care-needed-this-day"
                        a = id
                        b = "slot = ${slot}"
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
