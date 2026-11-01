id = 23
screen "log_person" {
    load {
        login {
            database = "log"
        }
    }
    seed = "#455A64"
    arg "id" {}

    state "title" {
        value = ""
    }
    state "subtitle" {
        value = ""
    }

    load {
        call {
            name = "log.read_entry"
            database = "log"
            into = "page"
            log_id = id
            skip = 0
            count = 1
        }
        if {
            when = bytes_len(page) >= 2630
            set {
                name = "title"
                value = trim(bytes_text(page, 45, 77))
            }
            set {
                name = "subtitle"
                value = "${trim(bytes_text(page, 24, 44))} · ${trim(bytes_text(page, 14, 23))}"
            }
        }
    }

    scaffold {
        top_app_bar {
            title = title
            subtitle = subtitle
            back = true
            tone = "primary_container"
        }
        embed {
            screen = ui("log_convo")
            a = id
        }
    }
}
