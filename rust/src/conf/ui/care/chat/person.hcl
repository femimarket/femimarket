screen "care_chat_person" {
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
    state "which" {
        value = "started"
    }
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
    state "query" {
        value = ""
    }
    state "results" {
        value = []
    }
    state "searching" {
        value = false
    }
    state "chat_shapes" {
        value = ["cookie_9_sided", "circle", "clover_4_leaf", "sunny", "cookie_6_sided", "arch", "soft_burst", "pill"]
    }
    state "tones" {
        value = ["primary_container", "secondary_container", "tertiary_container"]
    }
    state "on_tones" {
        value = ["on_primary_container", "on_secondary_container", "on_tertiary_container"]
    }
    load {
        set {
            name = "query"
            value = ""
        }
        set {
            name = "results"
            value = []
        }
    }
    effect {
        keys = [query]
        busy = "searching"
        set {
            name = "found"
            value = []
        }
        if {
            when = trim(query) != ""
            call {
                name = "user.name_search"
                into = "ids_text"
                bytes = trim(query)
            }
            if {
                when = str(ids_text) != ""
                set {
                    name = "ids"
                    value = split(ids_text, ",")
                }
                call {
                    name = "user.get_name1000"
                    into = "names_text"
                    bytes = str(ids_text)
                }
                set {
                    name = "names"
                    value = split(names_text, chr(31))
                }
                for {
                    over = range(0, size(ids))
                    as = "i"
                    set {
                        name = "found"
                        value = append(found, { id = number(ids[i]), name = names[i] })
                    }
                }
            }
        }
        set {
            name = "results"
            value = found
        }
    }
    scaffold {
        fill_max_size = true
        top_app_bar {
            title = which == "started" ? "Started by" : "Replied by"
            back = true
            tone = "primary_container"
            actions {
                if {
                    when = size(which == "started" ? started : replied) > 0
                    text_button {
                        label = "Clear"
                        on_click {
                            if {
                                when = which == "started"
                                set {
                                    name = "started"
                                    value = []
                                }
                                else {
                                    set {
                                        name = "replied"
                                        value = []
                                    }
                                }
                            }
                        }
                    }
                }
                text_button {
                    label = "Done"
                    on_click {
                        back {
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            text_field {
                filled = true
                value = query
                placeholder = "Search people"
                icon = "Search"
                single_line = true
                fill_max_width = true
                padding = 16
                on_change {
                    set {
                        name = "query"
                        value = it
                    }
                }
                trailing {
                    if {
                        when = query != ""
                        icon_button {
                            icon = "Clear"
                            description = "Clear search"
                            on_click {
                                set {
                                    name = "query"
                                    value = ""
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = size(which == "started" ? started : replied) > 0
                row {
                    scroll = "horizontal"
                    padding_start = 16
                    padding_end = 16
                    spaced_by = 8
                    for {
                        over = which == "started" ? started : replied
                        as = "p"
                        input_chip {
                            label = p.name
                            label_width_max = 200
                            icon = "Clear"
                            description = "Remove ${p.name}"
                            on_click {
                                if {
                                    when = which == "started"
                                    set {
                                        name = "started"
                                        value = remove(started, p)
                                    }
                                    else {
                                        set {
                                            name = "replied"
                                            value = remove(replied, p)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            lazy_column {
                weight = 1
                fill_max_width = true
                padding_bottom = 16
                if {
                    when = trim(query) != "" && !searching && size(results) == 0
                    list_item {
                        key = "none"
                        headline = "No people match \"${trim(query)}\""
                    }
                }
                for {
                    over = results
                    as = "r"
                    if {
                        when = find(which == "started" ? started : replied, "id", r.id) == -1
                        list_item {
                            key = "found${r.id}"
                            fill_max_width = true
                            headline {
                                text {
                                    value = r.name
                                    max_lines = 1
                                }
                            }
                            leading {
                                box {
                                    size = 48
                                    shape = chat_shapes[(r.id) % 8]
                                    background = tones[(r.id) % 3]
                                    content_align = "center"
                                    text {
                                        value = initials(r.name)
                                        style = "title_medium"
                                        color = on_tones[(r.id) % 3]
                                    }
                                }
                            }
                            on_click {
                                if {
                                    when = which == "started"
                                    set {
                                        name = "started"
                                        value = append(started, r)
                                    }
                                    else {
                                        set {
                                            name = "replied"
                                            value = append(replied, r)
                                        }
                                    }
                                }
                                set {
                                    name = "query"
                                    value = ""
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
