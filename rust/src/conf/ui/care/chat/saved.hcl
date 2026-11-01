screen "care_chat_saved" {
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
    state "lines" {
        value = {}
    }
    effect {
        keys = [saved]
        set {
            name = "built"
            value = {}
        }
        for {
            over = saved
            as = "s"
            set {
                name = "started_text"
                value = "started_by"
            }
            for {
                over = s.started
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
                over = s.replied
                as = "p"
                set {
                    name = "replied_text"
                    value = "${replied_text}${chr(31)}${p.id}"
                }
            }
            call {
                name = "chat.list_post_filter"
                into = "answer"
                bytes = "${started_text}${chr(30)}${replied_text}${chr(30)}time${chr(31)}${s.time}${chr(30)}"
            }
            set {
                name = "count"
                value = str(answer) == "" ? 0 : size(split(answer, ","))
            }
            set {
                name = "parts"
                value = []
            }
            if {
                when = size(s.started) == 1
                set {
                    name = "parts"
                    value = append(parts, "Started by ${s.started[0].name}")
                }
            }
            if {
                when = size(s.started) > 1
                set {
                    name = "parts"
                    value = append(parts, "Started by ${size(s.started)} people")
                }
            }
            if {
                when = size(s.replied) == 1
                set {
                    name = "parts"
                    value = append(parts, "Replied by ${s.replied[0].name}")
                }
            }
            if {
                when = size(s.replied) > 1
                set {
                    name = "parts"
                    value = append(parts, "Replied by ${size(s.replied)} people")
                }
            }
            if {
                when = s.time != "any"
                set {
                    name = "parts"
                    value = append(parts, get(time_names, s.time))
                }
            }
            set {
                name = "built"
                value = put(built, s.name, "${join(parts, " · ")} · ${count} ${count == 1 ? "post" : "posts"}")
            }
        }
        set {
            name = "lines"
            value = built
        }
    }
    scaffold {
        fill_max_size = true
        top_app_bar {
            title = "Saved filters"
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
            if {
                when = size(saved) == 0
                text {
                    key = "none"
                    value = "No saved filters. Set filters, then press Save filter."
                    style = "body_large"
                    padding = 16
                }
            }
            for {
                over = saved
                as = "s"
                list_item {
                    key = "saved${s.name}"
                    headline {
                        text {
                            value = s.name
                            max_lines = 1
                        }
                    }
                    supporting {
                        text {
                            value = has(lines, s.name) ? get(lines, s.name) : ""
                            max_lines = 2
                        }
                    }
                    on_click {
                        set {
                            name = "started"
                            value = s.started
                        }
                        set {
                            name = "replied"
                            value = s.replied
                        }
                        set {
                            name = "time"
                            value = s.time
                        }
                        back {
                        }
                        back {
                        }
                    }
                }
                divider {
                    key = "divider${s.name}"
                }
            }
        }
    }
}
