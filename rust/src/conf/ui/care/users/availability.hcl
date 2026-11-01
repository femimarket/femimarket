screen "care_user_service_user_availability" {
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
    state "day_names" {
        value = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    }
    state "meal_names" {
        value = ["morning", "lunch", "tea", "evening", "night"]
    }
    arg "id" {}

    state "personal" {
        value = []
    }
    state "rows" {
        value = []
    }
    state "draft" {
        value = []
    }
    state "reason" {
        value = ""
    }
    state "reason_dialog" {
        value = false
    }
    state "slot_menu" {
        value = null
    }
    state "rev" {
        value = 0
    }
    state "working" {
        value = false
    }
    state "grid_width" {
        value = 0
    }

    load {
        call {
            name = "user.list_personal"
            into = "personal"
            user_id = id
            ops = ["user_id_eq"]
        }
        call {
            name = "care.list_slot"
            into = "rows"
            user_id = id
            ops = ["user_id_eq"]
        }
        set {
            name = "draft"
            value = []
        }
        for {
            over = rows
            as = "row"
            set {
                name = "draft"
                value = append(draft, obj(row))
            }
        }
    }

    scaffold {
        top_app_bar {
            title = size(personal) > 0 ? "${personal[0].first_name} ${personal[0].last_name}'s Availability - care_user_service_user_availability" : ""
            back = true
            tone = "primary_container"
            below {
                animated_visibility {
                    visible = working
                    progress {
                        fill_max_width = true
                        height = 2
                        color = "primary"
                        track_color = "transparent"
                    }
                }
            }
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding = 24
            spaced_by = 12

            text {
                value = "Service User's Shift Pattern"
                style = "headline_medium"
            }
            text {
                value = "Each block is a shift. Long tap to edit shift rules. Toggle to allocate slot. An allocated slot is a shift the rota must cover every week. Nothing is saved until you tick, and every change needs a reason."
                style = "body_large"
                color = "on_surface_variant"
            }
            surface {
                fill_max_width = true
                shape = "rounded:12"
                color = "surface_container_low"
                column {
                    padding = 14
                    spaced_by = 6
                    constraints {
                        into = "grid_width"
                        flow_row {
                            scroll = grid_width < 600 ? "horizontal" : ""
                            fill_max_width = grid_width >= 600
                            vertical_spaced_by = 6
                            item_align = "bottom"
                            max_items = 8
                            for {
                                over = range(0, size(draft))
                                as = "cell"
                                for {
                                    over = [cell % 7 * 5 + floor(cell / 7)]
                                    as = "slot"
                                    for {
                                        over = [find_masked(draft, "availability", 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE, slot)]
                                        as = "index"
                                        if {
                                            when = cell % 7 == 0
                                            text {
                                                value = capitalize(meal_names[(slot) % 5])
                                                style = "body_medium"
                                                width = 74
                                                height = 36
                                                wrap_content_height = "center"
                                            }
                                        }
                                        column {
                                            width = grid_width < 600 ? 72 : -1
                                            weight = grid_width < 600 ? 0 : 1
                                            align = "center"
                                            spaced_by = 6
                                            if {
                                                when = cell < 7
                                                text {
                                                    value = substr(day_names[floor((slot) / 5)], 0, 3)
                                                    style = "body_small"
                                                    color = "on_surface_variant"
                                                }
                                            }
                                            box {
                                                fill_max_width = true
                                                margin = 2
                                                height = 32
                                                shape = "rounded:6"
                                                background = masked(draft[index].availability, CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE) == 0 ? "primary" : "surface_container_highest"
                                                on_click {
                                                    set {
                                                        name = "draft"
                                                        value = set_at(draft, index, put(draft[index], "availability", bit_xor(draft[index].availability, CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)))
                                                    }
                                                    set {
                                                        name = "rev"
                                                        value = rev + 1
                                                    }
                                                }
                                                on_long_press {
                                                    set {
                                                        name = "slot_menu"
                                                        value = draft[index].availability
                                                    }
                                                }
                                                menu {
                                                    expanded = slot_menu == draft[index].availability
                                                    on_dismiss {
                                                        set {
                                                            name = "slot_menu"
                                                            value = null
                                                        }
                                                    }
                                                    item {
                                                        label = "Rules"
                                                        on_click {
                                                            set {
                                                                name = "slot_menu"
                                                                value = null
                                                            }
                                                            navigate {
                                                                screen = "care/users/shift"
                                                                a = draft[index].id
                                                            }
                                                        }
                                                    }
                                                    item {
                                                        label = "Apply every other ${meal_names[(slot) % 5]}"
                                                        on_click {
                                                            set {
                                                                name = "slot_menu"
                                                                value = null
                                                            }
                                                            for {
                                                                over = range(0, size(draft))
                                                                as = "other"
                                                                if {
                                                                    when = other != index && masked(draft[other].availability, 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE) % 5 == slot % 5
                                                                    set {
                                                                        name = "draft"
                                                                        value = set_at(draft, other, merge(draft[other], pick(draft[index], ["duration_mins", "earliest_start", "end_time", "gender", "ideal_start", "latest_start", "max_early_leave_min", "max_late_mins", "permissioned_from", "permissioned_to", "slot_type", "staffs_early_leave_count", "staffs_required", "start_time", "weight"])))
                                                                    }
                                                                }
                                                            }
                                                            set {
                                                                name = "rev"
                                                                value = rev + 1
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            button {
                label = "Save"
                spinner = working
                enabled = rev > 0 && !working && differs(draft, rows)
                on_click {
                    set {
                        name = "reason_dialog"
                        value = true
                    }
                }
            }
        }
    }
    alert_dialog {
        visible = reason_dialog
        title = "Why is this changing?"
        on_dismiss {
            set {
                name = "reason_dialog"
                value = false
            }
        }
        content {
            text_field {
                value = reason
                label = "Reason"
                on_change {
                    set {
                        name = "reason"
                        value = it
                    }
                }
            }
        }
        confirm {
            text_button {
                label = "Save"
                enabled = !blank(reason)
                on_click {
                    busy = "working"
                    set {
                        name = "reason_dialog"
                        value = false
                    }
                    for {
                        over = range(0, size(draft))
                        as = "index"
                        if {
                            when = draft[index] != obj(rows[index])
                            call {
                                name = "care.patch_list_slot_availability"
                                id = draft[index].id
                                availability = draft[index].availability
                            }
                            call {
                                name = "care.patch_list_slot_slot_type"
                                id = draft[index].id
                                slot_type = draft[index].slot_type
                            }
                            call {
                                name = "care.patch_list_slot_earliest_start"
                                id = draft[index].id
                                earliest_start = draft[index].earliest_start
                            }
                            call {
                                name = "care.patch_list_slot_latest_start"
                                id = draft[index].id
                                latest_start = draft[index].latest_start
                            }
                            call {
                                name = "care.patch_list_slot_ideal_start"
                                id = draft[index].id
                                ideal_start = draft[index].ideal_start
                            }
                            call {
                                name = "care.patch_list_slot_permissioned_from"
                                id = draft[index].id
                                permissioned_from = draft[index].permissioned_from
                            }
                            call {
                                name = "care.patch_list_slot_permissioned_to"
                                id = draft[index].id
                                permissioned_to = draft[index].permissioned_to
                            }
                            call {
                                name = "care.patch_list_slot_duration_mins"
                                id = draft[index].id
                                duration_mins = draft[index].duration_mins
                            }
                            call {
                                name = "care.patch_list_slot_max_late_mins"
                                id = draft[index].id
                                max_late_mins = draft[index].max_late_mins
                            }
                            call {
                                name = "care.patch_list_slot_weight"
                                id = draft[index].id
                                weight = draft[index].weight
                            }
                            call {
                                name = "care.patch_list_slot_max_early_leave_min"
                                id = draft[index].id
                                max_early_leave_min = draft[index].max_early_leave_min
                            }
                            call {
                                name = "care.patch_list_slot_staffs_early_leave_count"
                                id = draft[index].id
                                staffs_early_leave_count = draft[index].staffs_early_leave_count
                            }
                            call {
                                name = "care.patch_list_slot_gender"
                                id = draft[index].id
                                gender = draft[index].gender
                            }
                            call {
                                name = "care.patch_list_slot_staffs_required"
                                id = draft[index].id
                                staffs_required = draft[index].staffs_required
                            }
                            call {
                                name = "care.create_list_doc"
                                user_id = me
                                b_id = draft[index].id
                                doc_type = CARE_LIST_DOC_DOC_TYPE_SLOT
                            }
                        }
                    }
                    call {
                        name = "care.list_slot"
                        into = "rows"
                        user_id = id
                        ops = ["user_id_eq"]
                    }
                    set {
                        name = "draft"
                        value = []
                    }
                    for {
                        over = rows
                        as = "row"
                        set {
                            name = "draft"
                            value = append(draft, obj(row))
                        }
                    }
                    set {
                        name = "rev"
                        value = 0
                    }
                    set {
                        name = "reason"
                        value = ""
                    }
                }
            }
        }
        dismiss {
            text_button {
                label = "Cancel"
                on_click {
                    set {
                        name = "reason_dialog"
                        value = false
                    }
                }
            }
        }
    }
}
