screen "timesheet_staff" {
    seed = "#6750A4"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    state "month_names" {
        value = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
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
    state "name_edit" {
        value = ""
    }
    state "period_edit" {
        value = ""
    }
    state "tried" {
        value = false
    }

    load {
        set {
            name = "name_edit"
            value = staff_name
        }
        set {
            name = "period_edit"
            value = pay_period
        }
    }

    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Staff details"
            back = true
            actions {
                text_button {
                    label = "Save"
                    on_click {
                        set {
                            name = "tried"
                            value = true
                        }
                        if {
                            when = !blank(name_edit) && !blank(period_edit)
                            set {
                                name = "staff_name"
                                value = name_edit
                            }
                            set {
                                name = "pay_period"
                                value = period_edit
                            }
                            back {}
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = 720
            padding = 16
            spaced_by = 8
            text_field {
                value = name_edit
                label = "Staff name"
                placeholder = "Enter your full name"
                icon = "Person"
                single_line = true
                fill_max_width = true
                error = tried && blank(name_edit)
                supporting = tried && blank(name_edit) ? "Staff name is required" : null
                on_change {
                    set {
                        name = "name_edit"
                        value = it
                    }
                }
            }
            text_field {
                value = period_edit
                label = "Pay period"
                placeholder = "e.g. 1st-30th April 2025"
                icon = "DateRange"
                single_line = true
                fill_max_width = true
                error = tried && blank(period_edit)
                supporting = tried && blank(period_edit) ? "Pay period is required" : null
                on_change {
                    set {
                        name = "period_edit"
                        value = it
                    }
                }
            }
            assist_chip {
                label = "Use current month"
                icon = "CalendarMonth"
                on_click {
                    set {
                        name = "period_edit"
                        value = "1st-${day_of_month(date_millis(month(today()) == 12 ? year(today()) + 1 : year(today()), month(today()) == 12 ? 1 : month(today()) + 1, 1) - 86400000)}th ${month_names[month(today()) - 1]} ${year(today())}"
                    }
                }
            }
        }
    }
}
