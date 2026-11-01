screen "logout" {
    seed = "#6750A4"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    load {
        logout {
            database = "care"
        }
        logout {
            database = "music"
        }
        logout {
            database = "timesheet"
        }
        logout {
            database = "rota"
        }
        logout {
            database = "log"
        }
        navigate {
            screen = ""
            replace = true
        }
    }
}
