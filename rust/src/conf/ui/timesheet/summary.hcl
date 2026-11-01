screen "timesheet_summary" {
    seed = "#6750A4"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    load {
        login {
            database = "timesheet"
        }
    }
    state "entries" {
        value = []
        local = true
        key = "ui.timesheet.entries"
        each = "id"
    }
    state "total" {
        value = 0
    }
    state "staff_name" {
        value = ""
        local = true
        key = "ui.timesheet.staff_name"
    }
    state "pay_period" {
        value = ""
        local = true
        key = "ui.timesheet.pay_period"
    }
    state "rows" {
        value = []
    }
    state "save_dialog" {
        value = false
    }
    state "password" {
        value = ""
    }
    state "html" {
        value = ""
    }
    state "hours" {
        value = 0
    }
    state "file" {
        value = null
    }
    state "saving" {
        value = false
    }
    state "signin_dialog" {
        value = false
    }
    state "login_password" {
        value = ""
    }
    state "short_days" {
        value = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    }
    state "visit_type" {
        value = ""
    }

    load {
        set {
            name = "total"
            value = count_where(entries, "live_in_care", true) * 8.58 + sum(entries, "long_shift_hours") + count_where(entries, "waking_night", true) * 9 + count_where(entries, "sleep_in", true) * 5 + sum(entries, "standard_hours") + count_where(entries, "forty_five_mins", true) * 0.75 + count_where(entries, "thirty_mins", true) * 0.5
        }
        set {
            name = "rows"
            value = reverse(sort_by(reverse(sort_by(entries, "time_from")), "date"))
        }
    }

    alert_dialog {
        visible = signin_dialog
        width = 280
        title = "Login"
        on_dismiss {
            set {
                name = "signin_dialog"
                value = false
            }
        }
        content {
            text_field {
                value = login_password
                label = "Password"
                password = true
                single_line = true
                error = error != ""
                supporting = error == "" ? null : error
                on_change {
                    set {
                        name = "login_password"
                        value = it
                    }
                }
                on_submit {
                    login {
                        database = "timesheet"
                        password = login_password
                    }
                    set {
                        name = "signin_dialog"
                        value = false
                    }
                    set {
                        name = "save_dialog"
                        value = true
                    }
                }
            }
        }
        confirm {
            button {
                label = "Login"
                on_click {
                    login {
                        database = "timesheet"
                        password = login_password
                    }
                    set {
                        name = "signin_dialog"
                        value = false
                    }
                    set {
                        name = "save_dialog"
                        value = true
                    }
                }
            }
        }
    }

    alert_dialog {
        visible = save_dialog
        width = 280
        title = "Save timesheet"
        on_dismiss {
            set {
                name = "save_dialog"
                value = false
            }
        }
        content {
            column {
                spaced_by = 16
                text {
                    value = "Your timesheet will open in your browser to save as a PDF. Set a password to protect it."
                    style = "body_medium"
                }
                text_field {
                    value = password
                    label = "Password"
                    supporting = "Anyone with the link and password can see it."
                    password = true
                    single_line = true
                    fill_max_width = true
                    on_change {
                        set {
                            name = "password"
                            value = it
                        }
                    }
                }
            }
        }
        confirm {
            text_button {
                label = "Open"
                spinner = saving
                enabled = !blank(password) && !saving
                on_click {
                    busy = "saving"
                    set {
                        name = "html"
                        value = "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Timesheet Invoice</title><style>body{font-family:Helvetica,Arial,sans-serif;margin:24px;font-size:12pt}h1{font-size:20pt;font-weight:normal;margin:0 0 12px}p{margin:4px 0}h2{font-size:12pt;font-weight:normal;margin:16px 0 6px}table{border-collapse:collapse;width:100%;font-size:8pt}th,td{border:1px solid #c8c8c8;padding:2mm;text-align:left}th{background:rgb(66,139,202);color:#fff;font-weight:bold}footer{margin-top:24px;text-align:center;font-size:8pt}@media print{button{display:none}}</style></head><body><button onclick=\"print()\">Save as PDF</button><h1>Timesheet Invoice</h1><p>Staff: ${blank(staff_name) ? "Not Specified" : replace(replace(replace(staff_name, "&", "&amp;"), "<", "&lt;"), ">", "&gt;")}</p><p>Pay Period: ${blank(pay_period) ? "Not Specified" : replace(replace(replace(pay_period, "&", "&amp;"), "<", "&lt;"), ">", "&gt;")}</p><p>Date Generated: ${pad(day_of_month(today()), 2)}/${pad(month(today()), 2)}/${year(today())}</p><table><tr><th>Date</th><th>Time</th><th>Service User</th><th>Post Code</th><th>Visit Type</th><th>Hours</th></tr>"
                    }
                    for {
                        over = rows
                        as = "e"
                        set {
                            name = "hours"
                            value = (e.live_in_care ? 8.58 : 0) + e.long_shift_hours + (e.waking_night ? 9 : 0) + (e.sleep_in ? 5 : 0) + e.standard_hours + (e.forty_five_mins ? 0.75 : 0) + (e.thirty_mins ? 0.5 : 0)
                        }
                        set {
                            name = "visit_type"
                            value = e.live_in_care ? "Live-in (8.58hrs)" : ""
                        }
                        if {
                            when = e.long_shift_hours > 0
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}Long Shift (${floor(round(e.long_shift_hours * 60) / 60)}hrs${round(e.long_shift_hours * 60) % 60 > 0 ? " ${round(e.long_shift_hours * 60) % 60}mins" : ""})"
                            }
                        }
                        if {
                            when = e.waking_night
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}Waking Night (9hrs)"
                            }
                        }
                        if {
                            when = e.sleep_in
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}Sleep-in (5hrs)"
                            }
                        }
                        if {
                            when = e.standard_hours > 0
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}Standard (${e.standard_hours}hr${e.standard_hours > 1 ? "s" : ""})"
                            }
                        }
                        if {
                            when = e.forty_five_mins
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}45mins"
                            }
                        }
                        if {
                            when = e.thirty_mins
                            set {
                                name = "visit_type"
                                value = "${visit_type}${blank(visit_type) ? "" : ", "}30mins"
                            }
                        }
                        set {
                            name = "html"
                            value = "${html}<tr><td>${short_days[weekday(e.date) - 1]} ${pad(day_of_month(e.date), 2)}/${pad(month(e.date), 2)}/${pad(year(e.date) % 100, 2)}</td><td>${clock_minutes(e.time_from)} - ${clock_minutes(e.time_to)}</td><td>${replace(replace(replace(e.initials, "&", "&amp;"), "<", "&lt;"), ">", "&gt;")}</td><td>${replace(replace(replace(e.postcode, "&", "&amp;"), "<", "&lt;"), ">", "&gt;")}</td><td>${visit_type}</td><td>${floor(round(hours * 100) / 100)}.${pad(round(hours * 100) % 100, 2)}</td></tr>"
                        }
                    }
                    set {
                        name = "html"
                        value = "${html}</table><h2>Summary</h2><table><tr><th>Live-in</th><th>Long Shift</th><th>Waking Night</th><th>Sleep-in</th><th>Standard Hours</th><th>45mins</th><th>30mins</th><th>Total Hours</th></tr><tr><td>${count_where(entries, "live_in_care", true) > 0 ? "${count_where(entries, "live_in_care", true)} (${floor(round(count_where(entries, "live_in_care", true) * 858) / 100)}.${pad(round(count_where(entries, "live_in_care", true) * 858) % 100, 2)}hrs)" : "0"}</td><td>${size(entries) - count_where(entries, "long_shift_hours", 0) > 0 ? "${size(entries) - count_where(entries, "long_shift_hours", 0)} (${floor(round(sum(entries, "long_shift_hours") * 60) / 60)}hrs${round(sum(entries, "long_shift_hours") * 60) % 60 > 0 ? " ${round(sum(entries, "long_shift_hours") * 60) % 60}mins" : ""})" : "0"}</td><td>${count_where(entries, "waking_night", true) > 0 ? "${count_where(entries, "waking_night", true)} (${count_where(entries, "waking_night", true) * 9}hrs)" : "0"}</td><td>${count_where(entries, "sleep_in", true) > 0 ? "${count_where(entries, "sleep_in", true)} (${count_where(entries, "sleep_in", true) * 5}hrs)" : "0"}</td><td>${size(entries) - count_where(entries, "standard_hours", 0) > 0 ? "${size(entries) - count_where(entries, "standard_hours", 0)} (${sum(entries, "standard_hours")}hrs)" : "0"}</td><td>${count_where(entries, "forty_five_mins", true) > 0 ? "${count_where(entries, "forty_five_mins", true)} (${floor(round(count_where(entries, "forty_five_mins", true) * 75) / 100)}.${pad(round(count_where(entries, "forty_five_mins", true) * 75) % 100, 2)}hrs)" : "0"}</td><td>${count_where(entries, "thirty_mins", true) > 0 ? "${count_where(entries, "thirty_mins", true)} (${floor(round(count_where(entries, "thirty_mins", true) * 50) / 100)}.${pad(round(count_where(entries, "thirty_mins", true) * 50) % 100, 2)}hrs)" : "0"}</td><td>${floor(round(total * 100) / 100)}.${pad(round(total * 100) % 100, 2)}</td></tr></table><footer>Generated on ${pad(day_of_month(today()), 2)}/${pad(month(today()), 2)}/${year(today())} ${clock(now())}</footer></body></html>"
                    }
                    call {
                        name = "asset.create_list_file"
                        database = "timesheet"
                        bytes = html
                        password = password
                        into = "file"
                    }
                    set {
                        name = "save_dialog"
                        value = false
                    }
                    open_uri {
                        url = "${api_url()}/timesheet/${file[0].id}.html"
                    }
                }
            }
        }
        dismiss {
            text_button {
                label = "Cancel"
                on_click {
                    set {
                        name = "save_dialog"
                        value = false
                    }
                }
            }
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Summary"
            back = true
            actions {
                text_button {
                    label = "Save"
                    on_click {
                        if {
                            when = logged_in("timesheet")
                            set {
                                name = "save_dialog"
                                value = true
                            }
                        }
                        if {
                            when = !logged_in("timesheet")
                            set {
                                name = "signin_dialog"
                                value = true
                            }
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = 720
            fill_max_width = true
            padding = 16
            spaced_by = 8
            text {
                value = "Total hours"
                style = "title_medium"
                color = "on_surface_variant"
            }
            text {
                value = "${floor(round(total * 100) / 100)}.${pad(round(total * 100) % 100, 2)} hrs"
                style = "display_medium"
            }
            text {
                value = "${size(entries) == 1 ? "1 entry" : "${size(entries)} entries"} · Submit by 12 noon on the cut-off date"
                style = "body_medium"
                color = "on_surface_variant"
            }
            text {
                value = "Visit types"
                style = "title_medium"
                padding_top = 24
            }
            flow_row {
                max_items = 2
                spaced_by = 12
                vertical_spaced_by = 12
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "Live-in care"
                            style = "label_large"
                        }
                        text {
                            value = "${floor(round(count_where(entries, "live_in_care", true) * 858) / 100)}.${pad(round(count_where(entries, "live_in_care", true) * 858) % 100, 2)} hrs"
                            style = "headline_small"
                        }
                        text {
                            value = count_where(entries, "live_in_care", true) == 1 ? "1 entry" : "${count_where(entries, "live_in_care", true)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "Long shift"
                            style = "label_large"
                        }
                        text {
                            value = "${floor(round(sum(entries, "long_shift_hours") * 60) / 60)} hrs${round(sum(entries, "long_shift_hours") * 60) % 60 > 0 ? " ${round(sum(entries, "long_shift_hours") * 60) % 60} mins" : ""}"
                            style = "headline_small"
                        }
                        text {
                            value = size(entries) - count_where(entries, "long_shift_hours", 0) == 1 ? "1 entry" : "${size(entries) - count_where(entries, "long_shift_hours", 0)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "Waking night"
                            style = "label_large"
                        }
                        text {
                            value = "${count_where(entries, "waking_night", true) * 9} hrs"
                            style = "headline_small"
                        }
                        text {
                            value = count_where(entries, "waking_night", true) == 1 ? "1 entry" : "${count_where(entries, "waking_night", true)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "Sleep-in"
                            style = "label_large"
                        }
                        text {
                            value = "${count_where(entries, "sleep_in", true) * 5} hrs"
                            style = "headline_small"
                        }
                        text {
                            value = count_where(entries, "sleep_in", true) == 1 ? "1 entry" : "${count_where(entries, "sleep_in", true)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "Standard hours"
                            style = "label_large"
                        }
                        text {
                            value = "${sum(entries, "standard_hours")} hrs"
                            style = "headline_small"
                        }
                        text {
                            value = size(entries) - count_where(entries, "standard_hours", 0) == 1 ? "1 entry" : "${size(entries) - count_where(entries, "standard_hours", 0)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "45 mins"
                            style = "label_large"
                        }
                        text {
                            value = "${count_where(entries, "forty_five_mins", true) * 45} mins"
                            style = "headline_small"
                        }
                        text {
                            value = count_where(entries, "forty_five_mins", true) == 1 ? "1 entry" : "${count_where(entries, "forty_five_mins", true)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
                outlined_card {
                    weight = 1
                    column {
                        padding = 16
                        text {
                            value = "30 mins"
                            style = "label_large"
                        }
                        text {
                            value = "${count_where(entries, "thirty_mins", true) * 30} mins"
                            style = "headline_small"
                        }
                        text {
                            value = count_where(entries, "thirty_mins", true) == 1 ? "1 entry" : "${count_where(entries, "thirty_mins", true)} entries"
                            style = "body_small"
                            color = "on_surface_variant"
                        }
                    }
                }
            }
        }
    }
}
