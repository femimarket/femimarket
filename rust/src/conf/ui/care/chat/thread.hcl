screen "care_chat_thread" {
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

    state "title" {
        value = ""
    }

    load {
        call {
            name = "chat.list_reply"
            into = "replies"
            post_id = id
            ops = ["post_id_eq"]
        }
        set {
            name = "first_time"
            value = 0
        }
        for {
            over = replies
            as = "reply"
            call {
                name = "http.text"
                into = "body"
                url = "${api_url()}/care/${reply.asset_id}.txt"
            }
            for {
                over = split(body, chr(30))
                as = "comment"
                if {
                    when = comment != ""
                    for {
                        over = [split(comment, chr(31))]
                        as = "fields"
                        if {
                            when = fields[12] == "" && (first_time == 0 || number(fields[0]) < first_time)
                            set {
                                name = "first_time"
                                value = number(fields[0])
                            }
                            set {
                                name = "title"
                                value = fields[1]
                            }
                        }
                    }
                }
            }
        }
    }

    scaffold {
        top_app_bar {
            title = title
            back = true
            tone = "primary_container"
        }
        embed {
            screen = "care-chat-convo"
            a = id
        }
    }
}
