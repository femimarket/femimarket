screen "care_chat_time" {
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
    state "time" {
        value = "any"
        local = true
        key = "ui.care_chat.time"
    }
    state "choices" {
        value = ["any", "last_hour", "today", "this_week", "older"]
    }
    state "time_names" {
        value = { any = "Any time", last_hour = "Last hour", today = "Today", this_week = "This week", older = "Older" }
    }
    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Time"
            back = true
            tone = "primary_container"
        }
        lazy_column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding_top = 8
            padding_bottom = 8
            for {
                over = choices
                as = "choice"
                list_item {
                    key = choice
                    headline = get(time_names, choice)
                    leading {
                        radio_button {
                            selected = time == choice
                        }
                    }
                    on_click {
                        set {
                            name = "time"
                            value = choice
                        }
                        back {
                        }
                    }
                }
            }
        }
    }
}
