screen "splash_homecare" {
    transition {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }
    load {
        set {
            name = "checked"
            value = false
        }
        login {
        }
    }
    seed = "#00897B"
    state "checked" {
        value = false
    }
    state "show_login" {
        value = false
    }
    state "password" {
        value = ""
    }
    state "why_y" {
        value = 0
    }
    state "belief_y" {
        value = 0
    }
    state "goal_y" {
        value = 0
    }

    load {
        if {
            when = logged_in("care")
            navigate {
                screen = "care/rota"
                replace = true
            }
        }
        set {
            name = "checked"
            value = true
        }
    }

    if {
        when = !checked || logged_in("care")
        progress {
            fill_max_width = true
        }
    }
    if {
        when = checked && !logged_in("care")
        scaffold {
            top_app_bar {
                title = "Homecare"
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
                    scroll_name = "page"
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
                        value = "This is a multiplatform domicilary care software. It runs on desktop, mobile and web. It makes running domiciliary care simple and efficient. You don't need clinical expertise to use this tool. It's designed to be easy to use and simple."
                        style = "body_large"
                    }
                    video {
                        url = "${api_url()}/api/care/splash-homecare/care-what-this-is.mp4"
                        loop = true
                        muted = true
                        content_scale = "crop"
                        fill_max_width = true
                        height = 200
                        shape = "extra_large"
                    }

                    text {
                        value = "The why"
                        style = "headline_small"
                    }
                    text {
                        value = "I supported the technical operations of a domiciliary care company and saw inefficient processes everywhere. I solved each independently before eventually deciding to turn into all to a full system."
                        style = "body_large"
                    }
                    box {
                        fill_max_width = true
                        height = 200
                        shape = "extra_large"
                        into_y = "why_y"
                        image {
                            url = "${api_url()}/api/care/splash-homecare/care-why.png"
                            content_scale = "crop"
                            fill_max_width = true
                            height = 280
                            parallax = 80
                            parallax_scroll = "page"
                            parallax_viewport = max_height
                            parallax_frame = 200
                            parallax_y = why_y
                        }
                    }

                    text {
                        value = "The belief"
                        style = "headline_small"
                    }
                    text {
                        value = "My background is in IT and I used technology to make things easier. Providing care and supporting people shouldn't be something made inconvenient because of inefficient processes that technology can solve. If it can be better, then I'd like to see it become a reality"
                        style = "body_large"
                    }
                    box {
                        fill_max_width = true
                        height = 200
                        shape = "extra_large"
                        into_y = "belief_y"
                        image {
                            url = "${api_url()}/api/care/splash-homecare/care-belief.jpg"
                            content_scale = "crop"
                            fill_max_width = true
                            height = 280
                            parallax = 80
                            parallax_scroll = "page"
                            parallax_viewport = max_height
                            parallax_frame = 200
                            parallax_y = belief_y
                        }
                    }

                    text {
                        value = "The goal"
                        style = "headline_small"
                    }
                    text {
                        value = "Make running a homecare business through modern technology an extremely easy convenient operation."
                        style = "body_large"
                    }
                    box {
                        fill_max_width = true
                        height = 200
                        shape = "extra_large"
                        into_y = "goal_y"
                        image {
                            url = "${api_url()}/api/care/splash-homecare/care-goal.png"
                            content_scale = "crop"
                            fill_max_width = true
                            height = 280
                            parallax = 80
                            parallax_scroll = "page"
                            parallax_viewport = max_height
                            parallax_frame = 200
                            parallax_y = goal_y
                        }
                    }

                    text {
                        value = "Service and cost"
                        style = "headline_small"
                    }
                    text {
                        value = "You run it on your own servers, which makes it free. You can also use this as is for a test drive."
                        style = "body_large"
                    }
                    text {
                        value = "How to use"
                        style = "headline_small"
                    }
                    text {
                        value = "Your username and password are automatically generated and can be changed later."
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
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "care/rota"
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
                                        password = password
                                    }
                                    set {
                                        name = "show_login"
                                        value = false
                                    }
                                    navigate {
                                        screen = "care/rota"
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
