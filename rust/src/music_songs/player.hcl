screen "music_songs_player" {
    seed = "#E91E63"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    arg "id" {}
    state "song" {
        value = null
    }
    state "loading" {
        value = true
    }

    load {
        call {
            name = "http.bytes"
            url = "${api_url()}/api/music-songs/song/${id}"
            into = "song"
        }
        set {
            name = "loading"
            value = false
        }
        call {
            name = "http.post"
            url = "${api_url()}/api/music-songs/log"
            body = bytes_put_text(bytes_put_number(bytes_put_number(bytes_new(640), 80, 8, id), 102, 1, 21), 160, "")
            or = ""
        }
    }

    box {
        fill_max_size = true
        background = "on_surface"
        if {
            when = song != null
            image {
                url = "${api_url()}/api/music-songs/file/${replace(bytes_text(song, 4384, 4416), chr(0), "")}"
                fill_max_size = true
                content_scale = "crop"
                blur = 40
            }
        }
        box {
            fill_max_size = true
            background = "on_surface@0.55"
        }
        surface {
            fill_max_size = true
            color = "transparent"
            content_color = "surface"
            column {
                fill_max_size = true
                safe_content_padding = true
                wrap_content_width = "center"
                width_in_max = 480
                fill_max_width = true
                padding = 16
                spaced_by = 16
                icon_button {
                    icon = "Close"
                    description = "Close player"
                    on_click {
                        back {
                        }
                    }
                }
                if {
                    when = error != ""
                    column {
                        spaced_by = 8
                        text {
                            value = "The song could not be loaded: ${error}"
                        }
                        button {
                            label = "Try again"
                            on_click {
                                reopen {
                                }
                            }
                        }
                    }
                }
                if {
                    when = error == "" && loading
                    column {
                        fill_max_width = true
                        spaced_by = 8
                        progress {
                            fill_max_width = true
                        }
                        text {
                            value = "Loading song…"
                        }
                    }
                }
                if {
                    when = song != null
                    column {
                        fill_max_width = true
                        spaced_by = 16
                        image {
                            url = "${api_url()}/api/music-songs/file/${replace(bytes_text(song, 4384, 4416), chr(0), "")}"
                            fill_max_width = true
                            height = 360
                            shape = "large"
                            content_scale = "crop"
                        }
                        text {
                            value = replace(bytes_text(song, 64, 192), chr(0), "")
                            style = "headline_small"
                            font_weight = "bold"
                            max_lines = 1
                        }
                        text {
                            value = replace(bytes_text(song, 192, 256), chr(0), "")
                            style = "body_large"
                            max_lines = 1
                        }
                        if {
                            when = audio_failed()
                            text {
                                value = "${replace(bytes_text(song, 64, 192), chr(0), "")} could not be played. Tap play to try again."
                                max_lines = 2
                            }
                        }
                        slider {
                            value = audio_position()
                            min = 0
                            max = audio_duration() > 0 ? audio_duration() : 1
                            description = "Scrub in the full screen player"
                            on_change {
                                call {
                                    name = "audio.seek"
                                    seconds = it
                                }
                            }
                        }
                        row {
                            fill_max_width = true
                            text {
                                value = clock_minutes(floor(audio_position()))
                                style = "label_medium"
                                weight = 1
                            }
                            text {
                                value = "-${clock_minutes(floor(audio_duration() > audio_position() ? audio_duration() - audio_position() : 0))}"
                                style = "label_medium"
                            }
                        }
                        row {
                            fill_max_width = true
                            arrangement = "center"
                            icon_button {
                                filled = true
                                size = 72
                                icon = audio_playing() ? "Pause" : "PlayArrow"
                                description = audio_playing() ? "Pause in the full screen player" : "Play in the full screen player"
                                on_click {
                                    if {
                                        when = audio_playing()
                                        call {
                                            name = "audio.pause"
                                        }
                                        else {
                                            call {
                                                name = "audio.seek"
                                                seconds = audio_position()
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
    }
}
