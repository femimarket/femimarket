screen "care_user_service_user_shift" {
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
    state "slot_type_names" {
        value = ["Breakfast30", "Breakfast45", "Breakfast60", "Lunch30", "Lunch45", "Lunch60", "Tea30", "Tea45", "Tea60", "Bedtime30", "Bedtime45", "Bedtime60", "LongHours", "WakingNight", "LiveIn"]
    }
    state "gender_names" {
        value = ["Female", "Male"]
    }
    arg "id" {}

    state "rows" {
        value = []
    }
    state "slot_type" {
        value = 0
    }
    state "earliest_start" {
        value = 0
    }
    state "latest_start" {
        value = 0
    }
    state "ideal_start" {
        value = 0
    }
    state "permissioned_from" {
        value = 0
    }
    state "permissioned_to" {
        value = 0
    }
    state "duration_mins" {
        value = 0
    }
    state "max_late_mins" {
        value = 0
    }
    state "weight" {
        value = 0
    }
    state "max_early_leave_min" {
        value = 0
    }
    state "staffs_early_leave_count" {
        value = 0
    }
    state "gender" {
        value = 0
    }
    state "staffs_required" {
        value = 0
    }
    state "rev" {
        value = 0
    }
    state "reason" {
        value = ""
    }
    state "reason_dialog" {
        value = false
    }
    state "slot_type_expanded" {
        value = false
    }
    state "gender_expanded" {
        value = false
    }
    state "picked" {
        value = 0
    }
    state "input_mode" {
        value = false
    }
    state "earliest_start_dialog" {
        value = false
    }
    state "latest_start_dialog" {
        value = false
    }
    state "ideal_start_dialog" {
        value = false
    }
    state "permissioned_from_dialog" {
        value = false
    }
    state "permissioned_to_dialog" {
        value = false
    }

    load {
        call {
            name = "care.list_slot"
            into = "rows"
            id = id
            ops = ["id_eq"]
        }
        set {
            name = "slot_type"
            value = rows[0].slot_type
        }
        set {
            name = "earliest_start"
            value = rows[0].earliest_start
        }
        set {
            name = "latest_start"
            value = rows[0].latest_start
        }
        set {
            name = "ideal_start"
            value = rows[0].ideal_start
        }
        set {
            name = "permissioned_from"
            value = rows[0].permissioned_from
        }
        set {
            name = "permissioned_to"
            value = rows[0].permissioned_to
        }
        set {
            name = "duration_mins"
            value = rows[0].duration_mins
        }
        set {
            name = "max_late_mins"
            value = rows[0].max_late_mins
        }
        set {
            name = "weight"
            value = rows[0].weight
        }
        set {
            name = "max_early_leave_min"
            value = rows[0].max_early_leave_min
        }
        set {
            name = "staffs_early_leave_count"
            value = rows[0].staffs_early_leave_count
        }
        set {
            name = "gender"
            value = rows[0].gender
        }
        set {
            name = "staffs_required"
            value = rows[0].staffs_required
        }
    }

    scaffold {
        top_app_bar {
            title = size(rows) > 0 ? "${day_names[floor((masked(rows[0].availability, 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)) / 5)]}${capitalize(meal_names[(masked(rows[0].availability, 255 - CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)) % 5])} Rules - care_user_service_user_shift" : ""
            subtitle = "Each week's rota is built from these rules."
            back = true
            tone = "primary_container"
            actions {
                icon_button {
                    icon = "Check"
                    description = "Save"
                    enabled = rev > 0 && (slot_type != rows[0].slot_type || earliest_start != rows[0].earliest_start || latest_start != rows[0].latest_start || ideal_start != rows[0].ideal_start || permissioned_from != rows[0].permissioned_from || permissioned_to != rows[0].permissioned_to || duration_mins != rows[0].duration_mins || max_late_mins != rows[0].max_late_mins || weight != rows[0].weight || max_early_leave_min != rows[0].max_early_leave_min || staffs_early_leave_count != rows[0].staffs_early_leave_count || gender != rows[0].gender || staffs_required != rows[0].staffs_required)
                    on_click {
                        set {
                            name = "reason_dialog"
                            value = true
                        }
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
            padding = 16
            spaced_by = 24

            column {
                fill_max_width = true
                spaced_by = 12
                text {
                    value = "What must be true for this shift to run"
                    style = "headline_small"
                }
                text {
                    value = "These are the rules the rota has to honour every week when it fills this slot. Every change needs a reason before it saves."
                    style = "body_large"
                }
            }
            if {
                when = size(rows) > 0
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Shift type"
                        style = "title_medium"
                    }
                    text {
                        value = "The named kind of visit this is."
                        style = "body_large"
                    }
                    dropdown {
                        value = slot_type_names[slot_type]
                        expanded = slot_type_expanded
                        label = "Shift type"
                        supporting = "Choose one."
                        placeholder = "Not set"
                        icon = "Category"
                        single_line = true
                        on_expand {
                            set {
                                name = "slot_type_expanded"
                                value = it
                            }
                        }
                        item {
                            label = "Not set"
                            on_click {
                                set {
                                    name = "slot_type"
                                    value = 1
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                                set {
                                    name = "slot_type_expanded"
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
                                        name = "slot_type"
                                        value = choice
                                    }
                                    set {
                                        name = "rev"
                                        value = rev + 1
                                    }
                                    set {
                                        name = "slot_type_expanded"
                                        value = false
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Earliest start"
                        style = "title_medium"
                    }
                    text {
                        value = "The earliest time shift can start without notifying service user"
                        style = "body_large"
                    }
                    text_field {
                        value = clock_minutes(earliest_start)
                        read_only = true
                        label = "Time"
                        supporting = "24-hour time."
                        placeholder = "Not set"
                        icon = "Schedule"
                        single_line = true
                        trailing {
                            icon_button {
                                icon = "Edit"
                                description = "Pick time"
                                on_click {
                                    set {
                                        name = "picked"
                                        value = earliest_start
                                    }
                                    set {
                                        name = "input_mode"
                                        value = false
                                    }
                                    set {
                                        name = "earliest_start_dialog"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                    dialog {
                        visible = earliest_start_dialog
                        on_dismiss {
                            set {
                                name = "earliest_start_dialog"
                                value = false
                            }
                        }
                        surface {
                            shape = "extra_large"
                            tonal = 6
                            color = "surface"
                            column {
                                padding = 24
                                align = "center"
                                text {
                                    value = "Earliest start"
                                    style = "label_medium"
                                    fill_max_width = true
                                    margin_bottom = 20
                                }
                                time_picker {
                                    value = picked
                                    input = input_mode
                                    on_change {
                                        set {
                                            name = "picked"
                                            value = it
                                        }
                                    }
                                }
                                row {
                                    height = 40
                                    fill_max_width = true
                                    time_mode_toggle {
                                        input = input_mode
                                        on_change {
                                            set {
                                                name = "input_mode"
                                                value = it
                                            }
                                        }
                                    }
                                    spacer {
                                        weight = 1
                                    }
                                    text_button {
                                        label = "Cancel"
                                        on_click {
                                            set {
                                                name = "earliest_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                    text_button {
                                        label = "OK"
                                        on_click {
                                            set {
                                                name = "earliest_start"
                                                value = picked
                                            }
                                            set {
                                                name = "rev"
                                                value = rev + 1
                                            }
                                            set {
                                                name = "earliest_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Latest start"
                        style = "title_medium"
                    }
                    text {
                        value = "The latest time shift can start without notifying service user"
                        style = "body_large"
                    }
                    text_field {
                        value = clock_minutes(latest_start)
                        read_only = true
                        label = "Time"
                        supporting = "24-hour time."
                        placeholder = "Not set"
                        icon = "Schedule"
                        single_line = true
                        trailing {
                            icon_button {
                                icon = "Edit"
                                description = "Pick time"
                                on_click {
                                    set {
                                        name = "picked"
                                        value = latest_start
                                    }
                                    set {
                                        name = "input_mode"
                                        value = false
                                    }
                                    set {
                                        name = "latest_start_dialog"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                    dialog {
                        visible = latest_start_dialog
                        on_dismiss {
                            set {
                                name = "latest_start_dialog"
                                value = false
                            }
                        }
                        surface {
                            shape = "extra_large"
                            tonal = 6
                            color = "surface"
                            column {
                                padding = 24
                                align = "center"
                                text {
                                    value = "Latest start"
                                    style = "label_medium"
                                    fill_max_width = true
                                    margin_bottom = 20
                                }
                                time_picker {
                                    value = picked
                                    input = input_mode
                                    on_change {
                                        set {
                                            name = "picked"
                                            value = it
                                        }
                                    }
                                }
                                row {
                                    height = 40
                                    fill_max_width = true
                                    time_mode_toggle {
                                        input = input_mode
                                        on_change {
                                            set {
                                                name = "input_mode"
                                                value = it
                                            }
                                        }
                                    }
                                    spacer {
                                        weight = 1
                                    }
                                    text_button {
                                        label = "Cancel"
                                        on_click {
                                            set {
                                                name = "latest_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                    text_button {
                                        label = "OK"
                                        on_click {
                                            set {
                                                name = "latest_start"
                                                value = picked
                                            }
                                            set {
                                                name = "rev"
                                                value = rev + 1
                                            }
                                            set {
                                                name = "latest_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Ideal start"
                        style = "title_medium"
                    }
                    text {
                        value = "The ideal start time you aim for"
                        style = "body_large"
                    }
                    text_field {
                        value = clock_minutes(ideal_start)
                        read_only = true
                        label = "Time"
                        supporting = "24-hour time."
                        placeholder = "Not set"
                        icon = "Schedule"
                        single_line = true
                        trailing {
                            icon_button {
                                icon = "Edit"
                                description = "Pick time"
                                on_click {
                                    set {
                                        name = "picked"
                                        value = ideal_start
                                    }
                                    set {
                                        name = "input_mode"
                                        value = false
                                    }
                                    set {
                                        name = "ideal_start_dialog"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                    dialog {
                        visible = ideal_start_dialog
                        on_dismiss {
                            set {
                                name = "ideal_start_dialog"
                                value = false
                            }
                        }
                        surface {
                            shape = "extra_large"
                            tonal = 6
                            color = "surface"
                            column {
                                padding = 24
                                align = "center"
                                text {
                                    value = "Ideal start"
                                    style = "label_medium"
                                    fill_max_width = true
                                    margin_bottom = 20
                                }
                                time_picker {
                                    value = picked
                                    input = input_mode
                                    on_change {
                                        set {
                                            name = "picked"
                                            value = it
                                        }
                                    }
                                }
                                row {
                                    height = 40
                                    fill_max_width = true
                                    time_mode_toggle {
                                        input = input_mode
                                        on_change {
                                            set {
                                                name = "input_mode"
                                                value = it
                                            }
                                        }
                                    }
                                    spacer {
                                        weight = 1
                                    }
                                    text_button {
                                        label = "Cancel"
                                        on_click {
                                            set {
                                                name = "ideal_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                    text_button {
                                        label = "OK"
                                        on_click {
                                            set {
                                                name = "ideal_start"
                                                value = picked
                                            }
                                            set {
                                                name = "rev"
                                                value = rev + 1
                                            }
                                            set {
                                                name = "ideal_start_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Permissioned from"
                        style = "title_medium"
                    }
                    text {
                        value = "The earliest time a shift can start that would require service user permission."
                        style = "body_large"
                    }
                    text_field {
                        value = clock_minutes(permissioned_from)
                        read_only = true
                        label = "Time"
                        supporting = "24-hour time."
                        placeholder = "Not set"
                        icon = "Schedule"
                        single_line = true
                        trailing {
                            icon_button {
                                icon = "Edit"
                                description = "Pick time"
                                on_click {
                                    set {
                                        name = "picked"
                                        value = permissioned_from
                                    }
                                    set {
                                        name = "input_mode"
                                        value = false
                                    }
                                    set {
                                        name = "permissioned_from_dialog"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                    dialog {
                        visible = permissioned_from_dialog
                        on_dismiss {
                            set {
                                name = "permissioned_from_dialog"
                                value = false
                            }
                        }
                        surface {
                            shape = "extra_large"
                            tonal = 6
                            color = "surface"
                            column {
                                padding = 24
                                align = "center"
                                text {
                                    value = "Permissioned from"
                                    style = "label_medium"
                                    fill_max_width = true
                                    margin_bottom = 20
                                }
                                time_picker {
                                    value = picked
                                    input = input_mode
                                    on_change {
                                        set {
                                            name = "picked"
                                            value = it
                                        }
                                    }
                                }
                                row {
                                    height = 40
                                    fill_max_width = true
                                    time_mode_toggle {
                                        input = input_mode
                                        on_change {
                                            set {
                                                name = "input_mode"
                                                value = it
                                            }
                                        }
                                    }
                                    spacer {
                                        weight = 1
                                    }
                                    text_button {
                                        label = "Cancel"
                                        on_click {
                                            set {
                                                name = "permissioned_from_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                    text_button {
                                        label = "OK"
                                        on_click {
                                            set {
                                                name = "permissioned_from"
                                                value = picked
                                            }
                                            set {
                                                name = "rev"
                                                value = rev + 1
                                            }
                                            set {
                                                name = "permissioned_from_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Permissioned to"
                        style = "title_medium"
                    }
                    text {
                        value = "The latest time a shift can start that would require service user permission"
                        style = "body_large"
                    }
                    text_field {
                        value = clock_minutes(permissioned_to)
                        read_only = true
                        label = "Time"
                        supporting = "24-hour time."
                        placeholder = "Not set"
                        icon = "Schedule"
                        single_line = true
                        trailing {
                            icon_button {
                                icon = "Edit"
                                description = "Pick time"
                                on_click {
                                    set {
                                        name = "picked"
                                        value = permissioned_to
                                    }
                                    set {
                                        name = "input_mode"
                                        value = false
                                    }
                                    set {
                                        name = "permissioned_to_dialog"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                    dialog {
                        visible = permissioned_to_dialog
                        on_dismiss {
                            set {
                                name = "permissioned_to_dialog"
                                value = false
                            }
                        }
                        surface {
                            shape = "extra_large"
                            tonal = 6
                            color = "surface"
                            column {
                                padding = 24
                                align = "center"
                                text {
                                    value = "Permissioned to"
                                    style = "label_medium"
                                    fill_max_width = true
                                    margin_bottom = 20
                                }
                                time_picker {
                                    value = picked
                                    input = input_mode
                                    on_change {
                                        set {
                                            name = "picked"
                                            value = it
                                        }
                                    }
                                }
                                row {
                                    height = 40
                                    fill_max_width = true
                                    time_mode_toggle {
                                        input = input_mode
                                        on_change {
                                            set {
                                                name = "input_mode"
                                                value = it
                                            }
                                        }
                                    }
                                    spacer {
                                        weight = 1
                                    }
                                    text_button {
                                        label = "Cancel"
                                        on_click {
                                            set {
                                                name = "permissioned_to_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                    text_button {
                                        label = "OK"
                                        on_click {
                                            set {
                                                name = "permissioned_to"
                                                value = picked
                                            }
                                            set {
                                                name = "rev"
                                                value = rev + 1
                                            }
                                            set {
                                                name = "permissioned_to_dialog"
                                                value = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Duration mins"
                        style = "title_medium"
                    }
                    text {
                        value = "How long does shift last in minutes"
                        style = "body_large"
                    }
                    text_field {
                        value = "${duration_mins}"
                        label = "Minutes"
                        supporting = "Whole minutes."
                        placeholder = "Not set"
                        icon = "Timelapse"
                        suffix = "mins"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "duration_mins"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Max late mins"
                        style = "title_medium"
                    }
                    text {
                        value = "Maximum minutes staff can arrive late to shift"
                        style = "body_large"
                    }
                    text_field {
                        value = "${max_late_mins}"
                        label = "Minutes"
                        supporting = "Whole minutes."
                        placeholder = "Not set"
                        icon = "Schedule"
                        suffix = "mins"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "max_late_mins"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Weight"
                        style = "title_medium"
                    }
                    text {
                        value = "On a scale of 1-10 how critical is shift coverage. 10 means missing it causes irreversible damage, 1 means bad but recoverable."
                        style = "body_large"
                    }
                    text_field {
                        value = "${weight}"
                        label = "Weight"
                        supporting = "A whole number."
                        placeholder = "Not set"
                        icon = "Scale"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "weight"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Max early leave min"
                        style = "title_medium"
                    }
                    text {
                        value = "Maximum minutes staff can leave shift early"
                        style = "body_large"
                    }
                    text_field {
                        value = "${max_early_leave_min}"
                        label = "Minutes"
                        supporting = "Whole minutes."
                        placeholder = "Not set"
                        icon = "Schedule"
                        suffix = "mins"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "max_early_leave_min"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Staffs early leave count"
                        style = "title_medium"
                    }
                    text {
                        value = "How many staff can leave shift early"
                        style = "body_large"
                    }
                    text_field {
                        value = "${staffs_early_leave_count}"
                        label = "Staff"
                        supporting = "A number of staff."
                        placeholder = "Not set"
                        icon = "Groups"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "staffs_early_leave_count"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Staffs required"
                        style = "title_medium"
                    }
                    text {
                        value = "How many staff required for shift"
                        style = "body_large"
                    }
                    text_field {
                        value = "${staffs_required}"
                        label = "Staff"
                        supporting = "A number of staff."
                        placeholder = "Not set"
                        icon = "Groups"
                        keyboard = "number"
                        single_line = true
                        on_change {
                            if {
                                when = number(it) != null
                                set {
                                    name = "staffs_required"
                                    value = number(it)
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                            }
                        }
                    }
                }
                column {
                    fill_max_width = true
                    spaced_by = 12
                    text {
                        value = "Gender"
                        style = "title_medium"
                    }
                    text {
                        value = "Shift require strictly male, female or no requirements"
                        style = "body_large"
                    }
                    dropdown {
                        value = gender_names[gender]
                        expanded = gender_expanded
                        label = "Gender"
                        supporting = "Choose one."
                        placeholder = "Not set"
                        icon = "Wc"
                        single_line = true
                        on_expand {
                            set {
                                name = "gender_expanded"
                                value = it
                            }
                        }
                        item {
                            label = "Not set"
                            on_click {
                                set {
                                    name = "gender"
                                    value = CARE_LIST_SLOT_GENDER_FEMALE
                                }
                                set {
                                    name = "rev"
                                    value = rev + 1
                                }
                                set {
                                    name = "gender_expanded"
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
                                        name = "gender"
                                        value = choice
                                    }
                                    set {
                                        name = "rev"
                                        value = rev + 1
                                    }
                                    set {
                                        name = "gender_expanded"
                                        value = false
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
                    set {
                        name = "reason_dialog"
                        value = false
                    }
                    if {
                        when = size(rows) > 0
                        call {
                            name = "care.patch_list_slot_slot_type"
                            id = rows[0].id
                            slot_type = slot_type
                        }
                        call {
                            name = "care.patch_list_slot_earliest_start"
                            id = rows[0].id
                            earliest_start = earliest_start
                        }
                        call {
                            name = "care.patch_list_slot_latest_start"
                            id = rows[0].id
                            latest_start = latest_start
                        }
                        call {
                            name = "care.patch_list_slot_ideal_start"
                            id = rows[0].id
                            ideal_start = ideal_start
                        }
                        call {
                            name = "care.patch_list_slot_permissioned_from"
                            id = rows[0].id
                            permissioned_from = permissioned_from
                        }
                        call {
                            name = "care.patch_list_slot_permissioned_to"
                            id = rows[0].id
                            permissioned_to = permissioned_to
                        }
                        call {
                            name = "care.patch_list_slot_duration_mins"
                            id = rows[0].id
                            duration_mins = duration_mins
                        }
                        call {
                            name = "care.patch_list_slot_max_late_mins"
                            id = rows[0].id
                            max_late_mins = max_late_mins
                        }
                        call {
                            name = "care.patch_list_slot_weight"
                            id = rows[0].id
                            weight = weight
                        }
                        call {
                            name = "care.patch_list_slot_max_early_leave_min"
                            id = rows[0].id
                            max_early_leave_min = max_early_leave_min
                        }
                        call {
                            name = "care.patch_list_slot_staffs_early_leave_count"
                            id = rows[0].id
                            staffs_early_leave_count = staffs_early_leave_count
                        }
                        call {
                            name = "care.patch_list_slot_gender"
                            id = rows[0].id
                            gender = gender
                        }
                        call {
                            name = "care.patch_list_slot_staffs_required"
                            id = rows[0].id
                            staffs_required = staffs_required
                        }
                        call {
                            name = "care.create_list_doc"
                            user_id = me
                            b_id = rows[0].id
                            doc_type = CARE_LIST_DOC_DOC_TYPE_SLOT
                        }
                    }
                    call {
                        name = "care.list_slot"
                        into = "rows"
                        id = id
                        ops = ["id_eq"]
                    }
                    set {
                        name = "slot_type"
                        value = rows[0].slot_type
                    }
                    set {
                        name = "earliest_start"
                        value = rows[0].earliest_start
                    }
                    set {
                        name = "latest_start"
                        value = rows[0].latest_start
                    }
                    set {
                        name = "ideal_start"
                        value = rows[0].ideal_start
                    }
                    set {
                        name = "permissioned_from"
                        value = rows[0].permissioned_from
                    }
                    set {
                        name = "permissioned_to"
                        value = rows[0].permissioned_to
                    }
                    set {
                        name = "duration_mins"
                        value = rows[0].duration_mins
                    }
                    set {
                        name = "max_late_mins"
                        value = rows[0].max_late_mins
                    }
                    set {
                        name = "weight"
                        value = rows[0].weight
                    }
                    set {
                        name = "max_early_leave_min"
                        value = rows[0].max_early_leave_min
                    }
                    set {
                        name = "staffs_early_leave_count"
                        value = rows[0].staffs_early_leave_count
                    }
                    set {
                        name = "gender"
                        value = rows[0].gender
                    }
                    set {
                        name = "staffs_required"
                        value = rows[0].staffs_required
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
