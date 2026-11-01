id = 32
router {
    start = "splash"
    default = "open"

    transition "fade" {
        enter = "fade_in"
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = "fade_out"
        millis = 600
    }

    transition "step" {
        enter = "slide_in_from_end"
        exit = "slide_out_to_start"
        pop_enter = "slide_in_from_start"
        pop_exit = "slide_out_to_end"
        millis = 600
    }

    transition "open" {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }

    transition "launch" {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }

    route "music" { transition = "fade" }
    route "music/studio" { transition = "fade" }
    route "music_songs" {
        folder = true
        transition = "fade"
    }
    route "music_songs/player" {
        folder = true
        transition = "open"
    }
    route "music/song/extract-genre" { transition = "step" }
    route "music/song/extract-image" { transition = "step" }
    route "music/song/extra-lyrics" { transition = "step" }
    route "music/song/extra-project" { transition = "step" }
    route "music/song/extracted-genre" { transition = "step" }
    route "music/song/extracted-image" { transition = "step" }
    route "music/song/extracted-lyrics" { transition = "step" }
    route "music/servers" { transition = "fade" }
    route "music/lyrics" { transition = "fade" }
    route "music/faqs" { transition = "fade" }
    route "music/blueprint" { transition = "fade" }
    route "music/scenes" { transition = "fade" }
    route "login" { transition = "fade" }
    route "splash_homecare" {
        folder = true
        transition = "launch"
    }
    route "care_work_job" {
        folder = true
        transition = "launch"
    }
    route "music/login" { transition = "launch" }
    route "legal" {
        screen = ui("legal")
    }
    route "care/login" {
        screen = ui("care_login")
        transition = "launch"
    }
    route "timesheet" {
        screen = ui("timesheet")
        transition = "launch"
    }
    route "timesheet/entry" {
        screen = ui("timesheet_entry")
        transition = "open"
    }
    route "timesheet/entry/visit-type" {
        screen = ui("timesheet_visit_type")
        transition = "step"
    }
    route "timesheet/entry/long-shift" {
        screen = ui("timesheet_long_shift")
        transition = "step"
    }
    route "timesheet/entry/standard-hours" {
        screen = ui("timesheet_standard_hours")
        transition = "step"
    }
    route "timesheet/staff" {
        screen = ui("timesheet_staff")
        transition = "open"
    }
    route "timesheet/summary" {
        screen = ui("timesheet_summary")
        transition = "open"
    }
    route "rota/login" {
        screen = ui("rota_login")
        transition = "launch"
    }
    route "rota" { transition = "fade" }
    route "rota/thread" { transition = "open" }
    route "log/login" {
        screen = ui("log_login")
        transition = "launch"
    }
    route "log" {
        screen = ui("log")
        transition = "fade"
    }
    route "log/person" {
        screen = ui("log_person")
        transition = "open"
    }
    route "care/rules" { transition = "fade" }
    route "settings" { transition = "fade" }
    route "care/rota" {
        screen = ui("carer_rota")
        transition = "fade"
    }
    route "care/jobs" { transition = "fade" }
    route "care/jobs/experience" { transition = "step" }
    route "care/jobs/skills" { transition = "step" }
    route "care/jobs/hours" { transition = "step" }
    route "care/jobs/shifts" {
        screen = ui("carer_jobs_shifts")
        transition = "step"
    }
    route "care/uncovered" { transition = "fade" }
    route "care/availability" { transition = "fade" }
    route "care/servers" { transition = "fade" }
    route "care/users" { transition = "fade" }
    route "care/tasks" { transition = "fade" }
    route "care/chat" {
        screen = ui("care_chat_post")
        transition = "fade"
    }
    route "care/account" { transition = "fade" }
    route "care/candidate-check" { transition = "fade" }
    route "care/register/names" { transition = "step" }
    route "care/register/contact" { transition = "step" }
    route "care/register/right-to-work" { transition = "step" }
    route "care/register/sponsorship" { transition = "step" }
    route "care/register/share-code" { transition = "step" }
    route "care/register/overseas" { transition = "step" }
    route "care/register/dbs" { transition = "step" }
    route "care/register/trading" { transition = "step" }
    route "care/register/bank" { transition = "step" }
    route "care/register/documents" { transition = "step" }
    route "care/register/history" { transition = "step" }
    route "care/register/references" { transition = "step" }
    route "care/register/health" { transition = "step" }
    route "care/register/equality" { transition = "step" }
    route "care/register/video" { transition = "step" }
    route "care/register/review" { transition = "step" }
    route "care/register/password" { transition = "step" }
    route "care/register/assessment" { transition = "step" }
    route "care/register/checklist" { transition = "step" }
    route "care/register/no-slots" { transition = "step" }
    route "care/register/done" { transition = "step" }
    route "care/carer-jobs" { transition = "fade" }
    route "care/chat/thread" {
        screen = ui("care_chat_thread")
        transition = "open"
    }
    route "care/chat/filters" {
        screen = ui("care_chat_filters")
        transition = "open"
    }
    route "care/chat/person" {
        screen = ui("care_chat_person")
        transition = "open"
    }
    route "care/chat/time" {
        screen = ui("care_chat_time")
        transition = "open"
    }
    route "care/chat/saved" {
        screen = ui("care_chat_saved")
        transition = "open"
    }
    route "care/users/id" {
        screen = ui("care_user_id")
        transition = "open"
    }
    route "care/users/date-of-birth" {
        screen = ui("care_user_date_of_birth")
        transition = "open"
    }
    route "care/users/availability" {
        screen = ui("care_user_service_user_availability")
        transition = "open"
    }
    route "care/users/shift" {
        screen = ui("care_user_service_user_shift")
        transition = "open"
    }
    route "care/availability/new" {
        screen = ui("carer_availability_new")
        transition = "open"
    }
    route "care/users/shift-wizard/is-same-as-day-before" {
        screen = ui("is_same_as_day_before")
        transition = "step"
    }
    route "care/users/shift-wizard/is-care-needed-this-day" {
        screen = ui("is_care_needed_this_day")
        transition = "step"
    }
    route "care/users/shift-wizard/is-care-needed-this-time" {
        screen = ui("is_care_needed_this_time")
        transition = "step"
    }
    route "care/users/shift-wizard/what-slot-type" {
        screen = ui("what_slot_type")
        transition = "step"
    }
    route "care/users/shift-wizard/what-ideal-start" {
        screen = ui("what_ideal_start")
        transition = "step"
    }
    route "care/users/shift-wizard/what-earliest-start" {
        screen = ui("what_earliest_start")
        transition = "step"
    }
    route "care/users/shift-wizard/what-latest-start" {
        screen = ui("what_latest_start")
        transition = "step"
    }
    route "care/users/shift-wizard/what-duration-mins" {
        screen = ui("what_duration_mins")
        transition = "step"
    }
    route "care/users/shift-wizard/what-staffs-required" {
        screen = ui("what_staffs_required")
        transition = "step"
    }
    route "care/users/shift-wizard/what-gender" {
        screen = ui("what_gender")
        transition = "step"
    }
    route "care/users/shift-wizard/what-max-late-mins" {
        screen = ui("what_max_late_mins")
        transition = "step"
    }
    route "care/users/shift-wizard/what-max-early-leave-min" {
        screen = ui("what_max_early_leave_min")
        transition = "step"
    }
    route "care/users/shift-wizard/what-staffs-early-leave-count" {
        screen = ui("what_staffs_early_leave_count")
        transition = "step"
    }
    route "care/users/shift-wizard/what-permissioned-from" {
        screen = ui("what_permissioned_from")
        transition = "step"
    }
    route "care/users/shift-wizard/what-permissioned-to" {
        screen = ui("what_permissioned_to")
        transition = "step"
    }
    route "care/users/shift-wizard/what-weight" {
        screen = ui("what_weight")
        transition = "step"
    }
    route "care/users/shift-wizard/what-reason" {
        screen = ui("what_reason")
        transition = "step"
    }
}
