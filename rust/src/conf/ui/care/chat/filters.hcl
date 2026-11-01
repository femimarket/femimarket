screen "care_chat_filters" {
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
    state "started" {
        value = []
        local = true
        key = "ui.care_chat.started"
    }
    state "replied" {
        value = []
        local = true
        key = "ui.care_chat.replied"
    }
    state "time" {
        value = "any"
        local = true
        key = "ui.care_chat.time"
    }
    state "saved" {
        value = []
        local = true
        key = "ui.care_chat.saved"
        each = "name"
    }
    state "time_names" {
        value = { any = "Any time", last_hour = "Last hour", today = "Today", this_week = "This week", older = "Older" }
    }
    state "count" {
        value = -1
    }
    state "counting" {
        value = false
    }
    state "naming" {
        value = false
    }
    state "filter_name" {
        value = ""
    }
    load {
        set {
            name = "naming"
            value = false
        }
        set {
            name = "filter_name"
            value = ""
        }
    }
    effect {
        keys = [started, replied, time]
        busy = "counting"
        if {
            when = size(started) > 0 || size(replied) > 0 || time != "any"
            set {
                name = "started_text"
                value = "started_by"
            }
            for {
                over = started
                as = "p"
                set {
                    name = "started_text"
                    value = "${started_text}${chr(31)}${p.id}"
                }
            }
            set {
                name = "replied_text"
                value = "replied_by"
            }
            for {
                over = replied
                as = "p"
                set {
                    name = "replied_text"
                    value = "${replied_text}${chr(31)}${p.id}"
                }
            }
            call {
                name = "chat.list_post_filter"
                into = "answer"
                bytes = "${started_text}${chr(30)}${replied_text}${chr(30)}time${chr(31)}${time}${chr(30)}"
            }
            set {
                name = "count"
                value = str(answer) == "" ? 0 : size(split(answer, ","))
            }
            else {
                call {
                    name = "chat.list_post"
                    into = "all"
                }
                set {
                    name = "count"
                    value = size(all)
                }
            }
        }
    }
    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Filters"
            back = true
            tone = "primary_container"
            actions {
                icon_button {
                    icon = "Bookmarks"
                    description = "Saved filters"
                    on_click {
                        navigate {
                            screen = "care/chat/saved"
                        }
                    }
                }
                if {
                    when = size(started) > 0 || size(replied) > 0 || time != "any"
                    icon_button {
                        icon = "BookmarkAdd"
                        description = "Save filter"
                        on_click {
                            set {
                                name = "naming"
                                value = true
                            }
                        }
                    }
                }
            }
        }
        lazy_column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding_top = 8
            padding_bottom = 8
            list_item {
                key = "started"
                headline = "Started by"
                supporting {
                    row {
                        text {
                            value = size(started) == 0 ? "Anyone" : started[0].name
                            max_lines = 1
                            width_in_max = 240
                        }
                        if {
                            when = size(started) > 1
                            text {
                                value = " +${size(started) - 1}"
                                max_lines = 1
                            }
                        }
                    }
                }
                trailing {
                    icon {
                        name = "KeyboardArrowRight"
                    }
                }
                on_click {
                    navigate {
                        screen = "care/chat/person"
                        b = "which = \"started\""
                    }
                }
            }
            divider {
                key = "d1"
            }
            list_item {
                key = "replied"
                headline = "Replied by"
                supporting {
                    row {
                        text {
                            value = size(replied) == 0 ? "Anyone" : replied[0].name
                            max_lines = 1
                            width_in_max = 240
                        }
                        if {
                            when = size(replied) > 1
                            text {
                                value = " +${size(replied) - 1}"
                                max_lines = 1
                            }
                        }
                    }
                }
                trailing {
                    icon {
                        name = "KeyboardArrowRight"
                    }
                }
                on_click {
                    navigate {
                        screen = "care/chat/person"
                        b = "which = \"replied\""
                    }
                }
            }
            divider {
                key = "d2"
            }
            list_item {
                key = "time"
                headline = "Time"
                supporting = get(time_names, time)
                trailing {
                    icon {
                        name = "KeyboardArrowRight"
                    }
                }
                on_click {
                    navigate {
                        screen = "care/chat/time"
                    }
                }
            }
            divider {
                key = "d3"
            }
            row {
                key = "apply"
                fill_max_width = true
                padding = 16
                spaced_by = 8
                align = "center"
                text_button {
                    label = "Clear all"
                    enabled = size(started) > 0 || size(replied) > 0 || time != "any"
                    on_click {
                        set {
                            name = "started"
                            value = []
                        }
                        set {
                            name = "replied"
                            value = []
                        }
                        set {
                            name = "time"
                            value = "any"
                        }
                    }
                }
                button {
                    label = count < 0 ? "Show posts" : "Show ${count} ${count == 1 ? "post" : "posts"}"
                    weight = 1
                    spinner = counting
                    on_click {
                        back {
                        }
                    }
                }
            }
        }
    }
    alert_dialog {
        visible = naming
        title = "Save filter"
        width = 280
        on_dismiss {
            set {
                name = "naming"
                value = false
            }
            set {
                name = "filter_name"
                value = ""
            }
        }
        content {
            text_field {
                value = filter_name
                label = "Name"
                single_line = true
                fill_max_width = true
                on_change {
                    set {
                        name = "filter_name"
                        value = it
                    }
                }
            }
        }
        confirm {
            text_button {
                label = "Save"
                enabled = trim(filter_name) != ""
                on_click {
                    set {
                        name = "kept"
                        value = []
                    }
                    for {
                        over = saved
                        as = "s"
                        if {
                            when = s.name != trim(filter_name)
                            set {
                                name = "kept"
                                value = append(kept, s)
                            }
                        }
                    }
                    set {
                        name = "saved"
                        value = append(kept, { name = trim(filter_name), started = started, replied = replied, time = time })
                    }
                    set {
                        name = "naming"
                        value = false
                    }
                    set {
                        name = "filter_name"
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
                        name = "naming"
                        value = false
                    }
                    set {
                        name = "filter_name"
                        value = ""
                    }
                }
            }
        }
    }
}
