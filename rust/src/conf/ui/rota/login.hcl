screen "rota_login" {
    transition {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }
    load {
        login {
            database = "rota"
        }
    }
    seed = "#2E7D32"
    state "show_login" {
        value = false
    }
    state "password" {
        value = ""
    }

    load {
        if {
            when = logged_in("rota")
            navigate {
                screen = "rota"
                replace = true
            }
        }
    }

    if {
        when = !logged_in("rota")
        scaffold {
            top_app_bar {
                title = "Rota"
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
                        value = "A chat assistant that writes your rota. You tell it about your care workers, your service users, timing, location and it handles the rest. It uses the information you give it to create rules, asks questions, and intelligently build your rota."
                        style = "body_large"
                    }
                    text {
                        value = "The why"
                        style = "headline_small"
                    }
                    text {
                        value = "I used to build rotas manually. I spent a long time getting it right, struggled to teach new staff, and just couldn't scale. I was tired of constant headaches. I realised every rota had something in common and decided to create formulae that could represent any rota."
                        style = "body_large"
                    }
                    text {
                        value = "The belief"
                        style = "headline_small"
                    }
                    text {
                        value = "A rota is made up of rules. Once you know your rules a computer can figure out how to create a rota that obeys them so we can focus on the brains while technology manifests the body. We shouldn't be spending time building rotas but writing rules and let the computer be the one to create perfect rotas every time."
                        style = "body_large"
                    }
                    text {
                        value = "The goal"
                        style = "headline_small"
                    }
                    text {
                        value = "Write your rules once and computer generates rotas forever."
                        style = "body_large"
                    }
                    text {
                        value = "Service and cost"
                        style = "headline_small"
                    }
                    text {
                        value = "This is a paid service."
                        style = "body_large"
                    }
                    text {
                        value = "How to use"
                        style = "headline_small"
                    }
                    text {
                        value = "Continue, then enter the password you were given. Every chat you start is yours to name; keep one for everything or one per subject."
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
                                        database = "rota"
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "rota"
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
                                        database = "rota"
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "rota"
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
