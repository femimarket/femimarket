// The template screen: pick the starting lines of every new entry, from the templates on the server, or start empty
// with just Hours. The pick is kept on this phone only.
screen "timesheet_template" {
    seed = "#5B4BDB"
    // How things move: press is the spring a tapped element squashes and bounces back with, fade how the glow
    // changes colour, roll how a changed digit rolls into place.
    state "press" {
        value = { spring = { damping = 0.5, stiffness = 1500 } }
    }
    state "fade" {
        value = { millis = 900 }
    }
    state "roll" {
        value = { millis = 300 }
    }
    // The picked template's name and its lines, { component, name, unit, subtracts } each; Today reads both.
    state "template" {
        value = ""
        local = true
        key = "timesheet.template"
    }
    state "template_lines" {
        value = []
        local = true
        key = "timesheet.template_lines"
    }
    // The templates from the server, { made, name, summary, lines } each, kept for when there is no connection.
    state "known" {
        value = []
        local = true
        key = "timesheet.known_templates"
    }
    // The eight components, in the order of the Line COMPONENT_ consts, each with the colour the page glows in while
    // one of its lines is in focus.
    state "components" {
        value = [
            { component = "time_span", title = "Time span", about = "A start and an end", icon = "Schedule", glow = "primary" },
            { component = "length", title = "Length of time", about = "Hours and minutes", icon = "Timelapse", glow = "tertiary" },
            { component = "number", title = "Number", about = "One number, with a unit if it has one", icon = "Summarize", glow = "secondary" },
            { component = "items", title = "Items with amounts", about = "Things and how many of each", icon = "Category", glow = "secondary" },
            { component = "name", title = "Name", about = "One name, offered again next time", icon = "Person", glow = "primary" },
            { component = "photos", title = "Photos", about = "Pictures from the camera or the phone", icon = "PhotoCamera", glow = "tertiary" },
            { component = "checklist", title = "Checklist", about = "Things to tick off", icon = "Check", glow = "secondary" },
            { component = "text", title = "Text", about = "Anything to write", icon = "Description", glow = "tertiary" },
        ]
    }
    // The colour the page glows in: the focused line's component's, else primary.
    state "glow" {
        value = "primary"
    }
    // Working values of the steps below.
    state "rows" {
        value = []
    }
    state "gathered" {
        value = []
    }
    state "place" {
        value = -1
    }

    // Template rows (320 bytes), as blob/template.rs lays them out.
    record "template" {
        size = 320
        made = number(64, 8)
        position = number(88, 2)
        component = number(90, 1)
        subtracts = number(91, 1)
        template = text(128, 64)
        name = text(192, 64)
        unit = text(256, 32)
    }

    // The server's templates, grouped by when each was built. With no connection the ones kept from last time stay.
    effect {
        keys = [true]
        call {
            name = "http.bytes"
            url = "${api_url()}/api/timesheet/templates"
            as = "template"
            into = "rows"
        }
        set {
            name = "gathered"
            value = []
        }
        for {
            over = range(0, size(rows))
            as = "r"
            set {
                name = "place"
                value = find(gathered, "made", rows[r].made)
            }
            if {
                when = place < 0
                set {
                    name = "gathered"
                    value = append(gathered, { made = rows[r].made, name = rows[r].template, summary = rows[r].name, lines = [{ component = components[rows[r].component - 1].component, name = rows[r].name, unit = rows[r].unit, subtracts = rows[r].subtracts == 1 }] })
                }
                else {
                    set {
                        name = "gathered"
                        value = set_at(gathered, place, merge(gathered[place], { summary = "${gathered[place].summary}, ${rows[r].name}", lines = append(gathered[place].lines, { component = components[rows[r].component - 1].component, name = rows[r].name, unit = rows[r].unit, subtracts = rows[r].subtracts == 1 }) }))
                    }
                }
            }
        }
        set {
            name = "known"
            value = gathered
        }
    }

    box {
        fill_max_size = true
        background = "surface"
        box {
            fill_max_size = true
            gradient = ["${glow}@0.55", "tertiary@0.35", "surface@0"]
            animate = fade
            blur = 90
        }
        surface {
            fill_max_size = true
            color = "transparent"
            content_color = "on_surface"
            column {
                fill_max_size = true
                scroll = "vertical"
                padding_horizontal = 24
                padding_top = 56
                padding_bottom = 48
                spaced_by = 28
                column {
                    spaced_by = 28
                    column {
                        spaced_by = 4
                        text {
                            value = "WELCOME"
                            style = "label_small"
                            color = "on_surface_variant"
                        }
                        text {
                            value = "What's your work?"
                            style = "display_medium"
                        }
                        text {
                            value = "Pick the closest. It only sets the lines each day starts with: add or remove any line later."
                            style = "body_medium"
                            color = "on_surface_variant"
                        }
                    }
                    column {
                        for {
                            over = known
                            as = "t"
                            list_item {
                                color = "transparent"
                                headline = t.name
                                supporting = t.summary
                                leading {
                                    icon {
                                        name = "Category"
                                        tint = "primary"
                                    }
                                }
                                trailing {
                                    if {
                                        when = template == t.name
                                        icon {
                                            name = "Check"
                                            tint = "primary"
                                        }
                                    }
                                }
                                scale = pressed ? 0.92 : 1
                                animate = press
                                on_click {
                                    set {
                                        name = "template"
                                        value = t.name
                                    }
                                    set {
                                        name = "template_lines"
                                        value = t.lines
                                    }
                                    navigate {
                                        screen = "timesheet"
                                        replace = true
                                    }
                                }
                            }
                        }
                        list_item {
                            color = "transparent"
                            headline = "Start empty"
                            supporting = "Just hours; pick every other line yourself"
                            leading {
                                icon {
                                    name = "Add"
                                    tint = "primary"
                                }
                            }
                            scale = pressed ? 0.92 : 1
                            animate = press
                            on_click {
                                set {
                                    name = "template"
                                    value = "Start empty"
                                }
                                set {
                                    name = "template_lines"
                                    value = [{ component = "time_span", name = "Hours", unit = "", subtracts = false }]
                                }
                                navigate {
                                    screen = "timesheet"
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
