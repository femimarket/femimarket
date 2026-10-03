id = 35037
screen "logout" {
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
        navigate {
            screen = "splash"
            replace = true
        }
    }
}
