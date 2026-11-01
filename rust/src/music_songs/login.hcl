screen "music_songs" {
    state "basic" {
        value = ""
        local = true
        key = "ui.music_songs.basic"
    }
    state "username" {
        value = ""
        local = true
        key = "ui.music_songs.username"
    }
    state "password" {
        value = ""
    }

    scaffold {
        top_app_bar {
            title = "Songs"
            back = back_count() > 1
        }
        column {
            fill_max_size = true
            wrap_content_width = "center"
            width_in_max = "expanded"
            fill_max_width = true
            padding = 16
            spaced_by = 16
            text {
                value = "Log in to search, play and explore the songs."
                style = "body_large"
            }
            text_field {
                value = username
                label = "Username"
                single_line = true
                fill_max_width = true
                on_change {
                    set {
                        name = "username"
                        value = it
                    }
                }
            }
            text_field {
                value = password
                label = "Password"
                password = true
                single_line = true
                fill_max_width = true
                error = basic != ""
                supporting = basic == "" ? null : "That username and password are wrong."
                on_change {
                    set {
                        name = "password"
                        value = it
                    }
                }
            }
            button {
                label = "Log in"
                enabled = !blank(username) && !blank(password)
                on_click {
                    set {
                        name = "basic"
                        value = "${username}:${password}"
                    }
                    reopen {
                    }
                }
            }
        }
    }
}
