screen "care_user_id" {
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
    arg "id" {}

    state "service_user" {
        value = []
    }
    state "personal" {
        value = []
    }

    load {
        call {
            name = "user.list_id"
            into = "service_user"
            id = id
            ops = ["id_eq"]
        }
        call {
            name = "user.list_personal"
            into = "personal"
            user_id = id
            ops = ["user_id_eq"]
        }
    }

    scaffold {
        top_app_bar {
            title = size(personal) > 0 ? "${personal[0].first_name} ${personal[0].last_name} - care_user_id" : ""
            subtitle = "Their profile, section by section"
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
            spaced_by = 10

            if {
                when = size(service_user) > 0
                list_item {
                    overline = "Name"
                    headline = size(personal) > 0 ? "${personal[0].first_name} ${personal[0].last_name}" : ""
                    color = "surface_container_low"
                    tonal = 1
                    shape = "rounded:10"
                    leading {
                        icon {
                            name = "Person"
                        }
                    }
                    trailing {
                        icon {
                            name = "KeyboardArrowRight"
                        }
                    }
                    on_click {
                        navigate {
                            screen = "care/users/name"
                            a = service_user[0].id
                        }
                    }
                }
                list_item {
                    overline = "Date of birth"
                    headline = size(personal) == 0 || personal[0].date_of_birth == 0 ? "Not set" : date_text(date_millis(USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM + shr(masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR), USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR), shr(masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH), USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH), masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY)))
                    color = "surface_container_low"
                    tonal = 1
                    shape = "rounded:10"
                    leading {
                        icon {
                            name = "Cake"
                        }
                    }
                    trailing {
                        icon {
                            name = "KeyboardArrowRight"
                        }
                    }
                    on_click {
                        navigate {
                            screen = "care/users/date-of-birth"
                            a = service_user[0].id
                        }
                    }
                }
                list_item {
                    overline = "Availability"
                    headline = "When they can be seen"
                    color = "surface_container_low"
                    tonal = 1
                    shape = "rounded:10"
                    leading {
                        icon {
                            name = "CalendarMonth"
                        }
                    }
                    trailing {
                        icon {
                            name = "KeyboardArrowRight"
                        }
                    }
                    on_click {
                        navigate {
                            screen = "care/users/availability"
                            a = service_user[0].id
                        }
                    }
                }
                list_item {
                    overline = "Shift Wizard"
                    headline = "Set the week up one question at a time"
                    color = "surface_container_low"
                    tonal = 1
                    shape = "rounded:10"
                    leading {
                        icon {
                            name = "AutoAwesome"
                        }
                    }
                    trailing {
                        icon {
                            name = "KeyboardArrowRight"
                        }
                    }
                    on_click {
                        navigate {
                            screen = "care/users/shift-wizard/is-care-needed-this-day"
                            a = service_user[0].id
                            b = "slot = 0"
                        }
                    }
                }
            }
        }
    }
}
