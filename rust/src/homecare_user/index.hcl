screen "homecare_user" {
    seed = "#00897B"
    transition {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 400
    }
    state "query" {
        value = ""
    }
    state "searched" {
        value = ""
    }
    // A Person STATUS_ const: 1 In care (live), 2 Paused, 3 Ended.
    state "status" {
        value = 1
    }
    // The fetched pages of people, each the server's rows as they came; starts[p] is the place of page p's first person.
    state "pages" {
        value = []
    }
    state "starts" {
        value = []
    }
    state "answer" {
        value = []
    }
    // How many people the pages hold, and how many match in all.
    state "shown" {
        value = 0
    }
    state "matches_header" {
        value = "0"
    }
    state "matches" {
        value = 0
    }
    state "loading" {
        value = true
    }
    state "fetching" {
        value = false
    }
    state "attempt" {
        value = 0
    }
    // Set by the reader when a fetch got no answer: true when the device has no connection.
    state "offline" {
        value = false
    }

    // Person rows (576 bytes), as blob/person.rs lays them out. Days are days since 1970.
    record "person" {
        size = 576
        review_due = number(76, 4)
        status = number(72, 1)
        last_name = text(80, 48)
        nhs_number = number(176, 8)
        ended = number(228, 4)
        id = number(232, 8)
        first_name = text(272, 32)
        postcode = text(480, 8)
    }
    // Log rows (640 bytes), as blob/log.rs lays them out.
    record "log" {
        size = 640
        person = number(80, 8)
        results = number(96, 4)
        kind = number(102, 1)
        query = text(160, 256)
    }

    load {
        call {
            name = "http.post"
            url = "${api_url()}/api/homecare-user/log"
            body = record("log", { kind = 10, results = 0, person = 0, query = "" })
            or = ""
        }
    }

    // The initial fetch of 90, or a search's first 30: on opening, on typing (once it pauses), on a filter chip and on
    // Try again.
    effect {
        keys = [query, status, attempt]
        busy = "loading"
        wait {
            millis = query == searched ? 0 : 300
        }
        set {
            name = "searched"
            value = query
        }
        // The list empties first, so a failed fetch never leaves another filter's or search's people on screen.
        set {
            name = "pages"
            value = []
        }
        set {
            name = "shown"
            value = 0
        }
        set {
            name = "matches"
            value = 0
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/homecare-user/people"
            q = query
            status = status
            skip = 0
            count = query == "" ? 90 : 30
            header = "matches"
            header_into = "matches_header"
            as = "person"
            into = "answer"
        }
        set {
            name = "pages"
            value = [answer]
        }
        set {
            name = "starts"
            value = [0]
        }
        set {
            name = "shown"
            value = size(answer)
        }
        set {
            name = "matches"
            value = number(matches_header)
        }
        if {
            when = query != ""
            call {
                name = "http.post"
                url = "${api_url()}/api/homecare-user/log"
                body = record("log", { kind = 11, results = matches, person = 0, query = query })
                or = ""
            }
        }
    }

    // Scrolling within 30 people of the end, or to the end, fetches the next 30, until no more match.
    effect {
        keys = [!loading && shown < matches && (contains(visible_keys("people"), "${shown - 30}") || contains(visible_keys("people"), "${shown - 1}"))]
        if {
            when = !loading && !fetching && shown < matches && (contains(visible_keys("people"), "${shown - 30}") || contains(visible_keys("people"), "${shown - 1}"))
            set {
                name = "fetching"
                value = true
            }
            call {
                name = "http.bytes"
                url = "${api_url()}/api/homecare-user/people"
                q = query
                status = status
                skip = shown
                count = 30
                as = "person"
                into = "answer"
                or = []
            }
            if {
                when = size(answer) > 0
                set {
                    name = "starts"
                    value = append(starts, shown)
                }
                set {
                    name = "pages"
                    value = append(pages, answer)
                }
                set {
                    name = "shown"
                    value = shown + size(answer)
                }
            }
            set {
                name = "fetching"
                value = false
            }
        }
    }

    scaffold {
        lazy_column {
            name = "people"
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding_start = 16
            padding_end = 16
            column {
                key = "head"
                fill_max_width = true
                padding_top = 32
                spaced_by = 12
                text {
                    value = "People"
                    style = "display_small"
                }
                text {
                    value = "Find anyone your team cares for by name, NHS number or postcode. Open them to see how to talk with them, what they need and when you visit."
                    style = "body_large"
                    color = "on_surface_variant"
                }
                row {
                    spaced_by = 8
                    padding_vertical = 8
                    button {
                        label = "Add a person"
                        icon = "Add"
                        on_click {
                            navigate {
                                screen = "homecare_user/add"
                            }
                        }
                    }
                }
                // A text field, not search_bar: the reader's search_bar takes no typing on web.
                text_field {
                    value = query
                    placeholder = "Name, NHS number or postcode"
                    icon = "Search"
                    single_line = true
                    filled = true
                    no_indicator = true
                    shape = "extra_large"
                    fill_max_width = true
                    on_change {
                        set {
                            name = "query"
                            value = it
                        }
                    }
                }
                row {
                    spaced_by = 8
                    filter_chip {
                        label = "In care"
                        selected = status == 1
                        on_click {
                            set {
                                name = "status"
                                value = 1
                            }
                        }
                    }
                    filter_chip {
                        label = "Paused"
                        selected = status == 2
                        on_click {
                            set {
                                name = "status"
                                value = 2
                            }
                        }
                    }
                    filter_chip {
                        label = "Ended"
                        selected = status == 3
                        on_click {
                            set {
                                name = "status"
                                value = 3
                            }
                        }
                    }
                }
            }
            if {
                when = error != ""
                column {
                    key = "error"
                    padding_vertical = 16
                    spaced_by = 8
                    // What didn't load, why, and what to do. A fetch with no answer (status 0) is worded here, since
                    // only the page knows what it was loading.
                    text {
                        value = error_status != 0 ? error : "${query != "" ? "Matches for \"${query}\"" : status == 2 ? "Paused people" : status == 3 ? "Ended people" : "People in care"} couldn't be loaded. ${offline ? "This device is offline. Connect to wifi or mobile data, then tap Try again." : "femi isn't answering. Try again in a minute, and tell the office if it keeps happening."}"
                        color = "error"
                        style = "body_medium"
                    }
                    if {
                        when = error_status == 0 || error_status >= 500
                        button {
                            label = "Try again"
                            on_click {
                                set {
                                    name = "attempt"
                                    value = attempt + 1
                                }
                            }
                        }
                        // A refused fetch (4xx) can't pass by trying again: the page itself has to be fetched afresh.
                        else {
                            outlined_button {
                                label = "Reload the page"
                                on_click {
                                    reopen {}
                                }
                            }
                        }
                    }
                }
            }
            if {
                when = error == "" && loading
                column {
                    key = "loading"
                    padding_vertical = 16
                    spaced_by = 8
                    progress {
                        fill_max_width = true
                    }
                    text {
                        value = query == "" ? "Loading people…" : "Searching for \"${query}\"…"
                        style = "body_large"
                        color = "on_surface_variant"
                    }
                }
            }
            if {
                when = error == "" && !loading && shown == 0
                column {
                    key = "empty"
                    padding_vertical = 16
                    spaced_by = 8
                    text {
                        value = query != "" ? "No one matches \"${query}\"." : status == 3 ? "No one's care has ended." : status == 2 ? "No one is paused." : "No one is in care yet."
                        style = "body_large"
                    }
                    outlined_button {
                        label = "Add a person"
                        on_click {
                            navigate {
                                screen = "homecare_user/add"
                            }
                        }
                    }
                }
            }
            if {
                when = error == "" && !loading && shown > 0
                text {
                    key = "count"
                    value = "${matches} ${matches == 1 ? "person" : "people"}"
                    style = "label_large"
                    color = "on_surface_variant"
                    padding_top = 8
                }
            }
            for {
                over = range(0, size(pages))
                as = "p"
                for {
                    over = range(0, size(pages[p]))
                    as = "i"
                    list_item {
                        key = "${starts[p] + i}"
                        headline = "${pages[p][i].last_name}, ${pages[p][i].first_name}"
                        supporting = "NHS ${substr(pad("${pages[p][i].nhs_number}", 10), 0, 3)} ${substr(pad("${pages[p][i].nhs_number}", 10), 3, 6)} ${substr(pad("${pages[p][i].nhs_number}", 10), 6, 10)} · ${pages[p][i].postcode}${pages[p][i].review_due * 86400000 < today() && pages[p][i].status != 3 ? " · review due" : ""}"
                        leading {
                            icon {
                                name = pages[p][i].status == 2 ? "Pause" : pages[p][i].status == 3 ? "Close" : "Person"
                            }
                        }
                        trailing {
                            if {
                                when = pages[p][i].status == 2
                                badge {
                                    label = "Paused"
                                    color = "tertiary_container"
                                    content_color = "on_tertiary_container"
                                }
                            }
                            if {
                                when = pages[p][i].status == 3
                                badge {
                                    label = "Ended ${date_text(pages[p][i].ended * 86400000)}"
                                    color = "surface_variant"
                                    content_color = "on_surface_variant"
                                }
                            }
                        }
                        on_click {
                            call {
                                name = "http.post"
                                url = "${api_url()}/api/homecare-user/log"
                                body = record("log", { kind = 12, results = 0, person = pages[p][i].id, query = "" })
                                or = ""
                            }
                            navigate {
                                screen = "homecare_user/person"
                                a = pages[p][i].id
                            }
                        }
                    }
                }
            }
            if {
                when = fetching
                progress {
                    key = "more"
                    fill_max_width = true
                    padding_vertical = 16
                }
            }
        }
    }
}
