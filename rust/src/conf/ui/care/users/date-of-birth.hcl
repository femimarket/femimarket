screen "care_user_date_of_birth" {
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

    state "personal" {
        value = []
    }
    state "selected" {
        value = null
    }
    state "working" {
        value = false
    }

    load {
        call {
            name = "user.list_personal"
            into = "personal"
            user_id = id
            ops = ["user_id_eq"]
        }
    }

    scaffold {
        top_app_bar {
            title = "Service user's date of birth - care_user_date_of_birth"
            subtitle = "Birthday"
            back = true
            tone = "primary_container"
            actions {
                icon_button {
                    icon = "Check"
                    description = "Save"
                    enabled = selected != null && !working
                    on_click {
                        busy = "working"
                        call {
                            name = "user.patch_list_personal_date_of_birth"
                            id = personal[0].id
                            date_of_birth = bit_or(bit_or(shl(year(selected) - USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM, USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR), shl(month(selected), USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH)), day_of_month(selected))
                        }
                        back {}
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
            spaced_by = 10

            if {
                when = size(personal) > 0
                date_picker {
                    value = personal[0].date_of_birth == 0 ? null : date_millis(USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM + shr(masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR), USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR), shr(masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH), USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH), masked(personal[0].date_of_birth, USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY))
                    max = now()
                    fill_max_width = true
                    on_change {
                        set {
                            name = "selected"
                            value = it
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
