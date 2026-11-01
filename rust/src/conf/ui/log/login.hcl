screen "log_login" {
    transition {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }
    load {
        login {
            database = "log"
        }
    }
    seed = "#455A64"
    state "show_login" {
        value = false
    }
    state "password" {
        value = ""
    }

    load {
        if {
            when = logged_in("log")
            navigate {
                screen = "log"
                replace = true
            }
        }
    }

    if {
        when = !logged_in("log")
        scaffold {
            top_app_bar {
                title = "Logs"
                back = back_count() > 1
                tone = "primary_container"
                actions {
                    text_button {
                        label = "Continue"
                        on_click {
                            set {
                                name = "show_login"
                                value = true
                            }
                        }
                    }
                }
            }
            constraints {
                fill_max_size = true
                column {
                    fill_max_size = true
                    scroll = "vertical"
                    wrap_content_width = "center"
                    width_in_max = "expanded"
                    fill_max_width = true
                    padding = 16
                    spaced_by = 16

                    text {
                        value = "What this is"
                        style = "headline_small"
                    }
                    text {
                        value = "Every request a logged-in person sends to the server, saved in the order it arrived, one line each: when, which app, who, what and how it answered."
                        style = "body_large"
                    }
                    text {
                        value = "How to use"
                        style = "headline_small"
                    }
                    text {
                        value = "Continue, then enter the password you were given. Pick a person to read their requests, newest first."
                        style = "body_large"
                    }
                    if {
                        when = error != ""
                        text {
                            value = error
                        }
                    }
                    alert_dialog {
                        visible = show_login
                        width = 280
                        title = "Login"
                        on_dismiss {
                            set {
                                name = "show_login"
                                value = false
                            }
                        }
                        content {
                            text_field {
                                value = password
                                label = "Password"
                                password = true
                                single_line = true
                                error = error != ""
                                supporting = error == "" ? null : error
                                on_change {
                                    set {
                                        name = "password"
                                        value = it
                                    }
                                }
                                on_submit {
                                    login {
                                        database = "log"
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "log"
                                        replace = true
                                    }
                                }
                            }
                        }
                        confirm {
                            button {
                                label = "Login"
                                on_click {
                                    login {
                                        database = "log"
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "log"
                                        replace = true
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
