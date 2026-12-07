package market.femi

// The page the app opens on, as HCL: the chat with the AI. It is part of the app's own code, so it is inside the app
// on every platform. At start a device that keeps no chat.hcl is given this text as that file, and the page is opened
// from the file as any page is (ui/UiRouter.kt, Router and fetchPage). In a $$ raw text a single dollar sign is
// itself, so the HCL is written as HCL.
val firstPageHcl = $$"""screen "chat" {
    seed = "#4F5B93"
    # Plain grey surfaces, with the seed kept as the one accent colour.
    style = "rainbow"

    # What the page keeps about a chat beside its messages: its name ("" until it has one), what its user said first, and
    # when it was last answered, in ms. One row, in a table of its own: chat.chat_head.<chat id>.
    record "chat_head" {
        size = 512
        title = text(0, 120)
        first = text(120, 384)
        updated = number(504, 8)
    }
    # The AI. The page says everything about it; the reader only runs Koog as the page asks. ai_providers is the
    # providers the page knows by name: for each, which of Koog's providers it is spoken to as (format), its address,
    # its model and the model's two sizes (OpenAI's and Google's as Koog's own lists of their models give them). The
    # three are the ones whose Koog client hands the picture the tool see takes on to the model; openai is OpenAI's
    # Responses API.
    # The device picks one with the setting provider ("/set provider openai" in the chat box; anthropic when it keeps
    # none) and may keep its own value for any of the five under <name>.format, <name>.url, <name>.model,
    # <name>.context_length and <name>.max_output_tokens: a kept value wins over this list's. A name this list lacks is
    # the device's own provider, made of its kept values alone. The key is the device's: the setting <name>.key, which
    # "/set anthropic.key <key>" keeps. ai_model is the provider a request goes to, worked out when a request starts and
    # when /set keeps a setting.
    state "ai_providers" {
        value = { anthropic = { format = "anthropic", url = "https://api.anthropic.com", model = "claude-opus-5-5", context_length = 1000000, max_output_tokens = 128000 }, openai = { format = "openai", url = "https://api.openai.com", model = "gpt-5.4", context_length = 1050000, max_output_tokens = 128000 }, google = { format = "google", url = "https://generativelanguage.googleapis.com", model = "gemini-2.5-pro", context_length = 1048576, max_output_tokens = 65536 } }
    }
    state "ai_model" {
        value = { name = "anthropic", format = "anthropic", url = "https://api.anthropic.com", model = "claude-opus-5-5", context_length = 1000000, max_output_tokens = 128000 }
    }
    # The file this page is, among the files this device keeps: the model changes the page by changing this file.
    state "ai_own_file" {
        value = "chat.hcl"
    }
    # What the model is told first. It never changes, so the provider keeps it (prompt caching).
    state "ai_system" {
        value = "You operate an app for its user. The app is a reader that runs pages written in HCL. You see and change the open page with these tools.\nlook: what the open page holds right now: its state values (a long one by its start and its length), its records with their layout, the names of its steps blocks, and what is on screen, each control with the line its events start at. look with detail \"state NAME\" gives one state in full, \"steps NAME\" one named steps block, and \"line N\" the block that starts at that line: read what a control does there before you do the same.\nrun: HCL the reader runs on the open page. Top-level step blocks (set, call, if, for, run and the like) run in order with the page's own state, steps and functions. A state \"NAME\" { value = ... } block makes a state the page does not have yet. It takes no parts: what the page shows is changed in the page's file. The answer is ok with the states that changed, or the error to mend.\ngrammar: with a name, what that step, part, function, call or block is for, what it takes and what its events give, and then how the open page uses it, as HCL. grammar \"part\" is what every part takes. Ask it before you use a name you have not used: do not guess what a block takes. Every name this reader knows is listed at the end of this: its steps, calls, functions, parts, slots, icons, text styles, font weights, colors and shapes. Pick from those: a name that is not there cannot be drawn.\nsee: a picture of the open page as this screen draws it now. look tells what the page holds; only see tells how it looks on this screen, which may be a phone or a wide window. After you change what the page shows, see it, and mend what is cut off, squeezed, hidden or out of place before you answer.\npress, type and drag: a hand on the page's controls. look gives each control with the line each of its events starts at. press, type and drag take that line and run the event as a finger, the keyboard or a drag runs it, with the control's own values, and answer with the states that changed, the page's error among them. A control drawn for the items of a list also needs rows: which item, counted from 1, and for a list inside a list one number for each, the outer list first. What a finger could not do is refused, with the reason: a control that is greyed out, inside something closed, or not drawn now. For a page you opened over this one, give its name as screen, to look as well. After you make or change a control, try it with them before you answer: a control that looks right can still do nothing, or the wrong thing, when it is pressed, typed in or dragged. They do not tell whether something drawn over a control hides it: see shows that.\nFiles. The open page is the file ${ai_own_file} among the files this device keeps: what the page shows and does is that text. run does something now (a step, a change to the data). To change the page itself (a new control, a changed layout, a new or changed steps block), change its file: find gives the lines of a file that hold a text, read gives lines of a file, edit puts a new text in place of one exact piece of the file, and write keeps a whole file. The old text of an edit must be in the file exactly once, with its spaces and line ends, so give enough of it. A .hcl text that is not a page this reader can open is not written, and you get why with the line. After a good edit or write of a page's file, that page shows the change at once wherever it is open, and keeps its values.\nCommands. In the chat box a line that starts with / is a command. The page runs it itself: nothing of that line reaches you, and you cannot run a command. There are two: /set key value keeps the text setting key on this device, where kept(key) reads it, and /help lists the commands. The key this chat uses for the model is the setting NAME.key, where NAME is what the setting provider holds, and anthropic when it holds nothing. When the user asks which commands there are, name them and how each is typed.\nApps. An app is one HCL file this device keeps, NAME.hcl, holding one screen \"NAME\" { } block. To make an app, keep its file with write: the names a page can hold are listed at the end of this, grammar with a name shows one in use, and read on chat.hcl shows a whole page in use. To load the app NAME, run navigate { screen = \"NAME\" }: the app opens over the chat. First see that the device keeps it: run state \"app_size\" { value = 0 } and call { name = \"file.size\" file = \"NAME.hcl\" into = \"app_size\" }. When app_size is -1 there is no such file: say so and load nothing.\nLook before you act. Use what the page already has: the steps its own controls run. When you are done, tell the user what you did in one or two plain sentences."
    }
    # The reader's own list of names (reader.grammar): it goes to the model after ai_system with every request, as a
    # tool list does. It is the same text each time, so the provider keeps that too.
    state "ai_names" {
        value = ""
    }
    # The model's tools. Each runs one of this page's steps blocks: the model's arguments are in ai_args, and
    # ai_result is the answer it gets.
    state "ai_tools" {
        value = [
            { name = "look", description = "What the open page holds right now. No detail: every state, the records with their layout, the steps blocks' names and what is on screen, each control with the line its events start at.", parameters = [{ name = "detail", description = "\"state NAME\" for one state in full, \"steps NAME\" for one steps block as HCL, \"line N\" for the block that starts at that line as HCL, or nothing" }, { name = "screen", description = "the name of another page that is open now, to look at that one: an app you loaded, as hello for hello.hcl. Nothing for this page" }], steps = "ai_tool_look", args_into = "ai_args", result = "ai_result" },
            { name = "run", description = "Runs HCL on the open page: step blocks run in order, a state block makes a new state. It takes no parts. Answers ok with the states that changed, or the error.", parameters = [{ name = "hcl", description = "the HCL text" }], steps = "ai_tool_run", args_into = "ai_args", result = "ai_result" },
            { name = "grammar", description = "What one step, part, function, call or block is for, what it takes and what its events give; then how the open page uses it, as HCL. The names themselves are listed in what you were told first.", parameters = [{ name = "name", description = "a step, part, function or call" }], steps = "ai_tool_grammar", args_into = "ai_args", result = "ai_result" },
            { name = "find", description = "The lines of a file this device keeps that hold a text: each as its number, a colon and a space, then the line. At most 40 lines are given.", parameters = [{ name = "file", description = "the file's name, as stories.hcl" }, { name = "text", description = "the text to look for, exactly" }], steps = "ai_tool_find", args_into = "ai_args", result = "ai_result" },
            { name = "read", description = "Lines of a file this device keeps: each as its number, a colon and a space, then the line. 200 lines from the first when no more is said, at most 400 at once.", parameters = [{ name = "file", description = "the file's name" }, { name = "from", description = "the number of the first line wanted, or nothing for 1" }, { name = "count", description = "how many lines, or nothing for 200" }], steps = "ai_tool_read", args_into = "ai_args", result = "ai_result" },
            { name = "edit", description = "Puts a new text in place of one exact piece of a file this device keeps. The old text must be in the file exactly once. A .hcl file that would no longer be a page is not written. Answers ok, or the error.", parameters = [{ name = "file", description = "the file's name" }, { name = "old", description = "the text to take out, exactly as it is in the file, without line numbers" }, { name = "new", description = "the text to put in its place" }], steps = "ai_tool_edit", args_into = "ai_args", result = "ai_result" },
            { name = "write", description = "Keeps a whole file on this device, in place of the one of that name when there is one. A .hcl text that is not a page is not written. Answers ok, or the error.", parameters = [{ name = "file", description = "the file's name" }, { name = "text", description = "the whole text of the file" }], steps = "ai_tool_write", args_into = "ai_args", result = "ai_result" },
            { name = "see", description = "A picture of the open page as this screen draws it now. Use it after you change what the page shows: what is cut off, squeezed or hidden shows only in the picture. A dialog, menu or sheet that is open over the page is in it.", parameters = [], steps = "ai_tool_see", args_into = "ai_args", result = "ai_picture" },
            { name = "press", description = "Presses a control as a finger does: runs the event that starts at the line look gives beside the control (on_click, on_long_press, on_tap, on_dismiss and the like). Refused, with the reason, when a finger could not press it. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the event starts at, as look gives it" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "x", description = "only for an on_tap that reads where it was tapped: the place inside the control, in dp from its left edge" }, { name = "y", description = "that place, in dp from the control's top edge" }, { name = "value", description = "only for an event the control itself hands a value, as a slider's on_change gets the slider's number: that value" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_press", args_into = "ai_args", result = "ai_result" },
            { name = "drag", description = "Drags a control as a finger does: runs its on_drag_start when it has one, then its on_drag with the whole move, then its on_drag_end when it has one. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the control's on_drag starts at, as look gives it" }, { name = "delta_x", description = "how far the finger moves to the right, in dp; a minus number is to the left; nothing for 0" }, { name = "delta_y", description = "how far the finger moves down, in dp; a minus number is up; nothing for 0" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_drag", args_into = "ai_args", result = "ai_result" },
            { name = "type", description = "Types into a text field as the keyboard does: runs the field's on_change with the text, as a text. For a slider, or another control that hands its event a number, use press with value. Answers with the states that changed, the page's error among them.", parameters = [{ name = "line", description = "the line the field's on_change starts at, as look gives it" }, { name = "text", description = "the whole text the field holds after the typing" }, { name = "rows", description = "for a control drawn for the items of a list: which item, counted from 1; for a list inside a list one number for each list, the outer list first, as 2, 3. Nothing for a control in no list" }, { name = "screen", description = "the name of another open page the control is on, as hello for an app hello.hcl you loaded, or nothing for this page" }], steps = "ai_tool_type", args_into = "ai_args", result = "ai_result" }
        ]
    }
    state "ai_args" {
        value = {}
    }
    state "ai_result" {
        value = ""
    }
    # What the file tools hold while one of them works, emptied when it is done: the file's name, its size, its bytes,
    # its lines, its text, how many times a text was found, the lines a read gives, and what the check said.
    state "ai_file_name" {
        value = ""
    }
    state "ai_file_size" {
        value = 0
    }
    state "ai_file_bytes" {
        value = ""
    }
    state "ai_file_lines" {
        value = []
    }
    state "ai_file_text" {
        value = ""
    }
    state "ai_file_found" {
        value = 0
    }
    state "ai_file_from" {
        value = 0
    }
    state "ai_file_to" {
        value = 0
    }
    state "ai_file_check" {
        value = ""
    }
    # The picture of the page the see tool last took, as the bytes of a PNG.
    state "ai_picture" {
        value = ""
    }
    # What the start and the end of a drag answered, while the drag tool works.
    state "ai_fired" {
        value = ""
    }
    # A chat with the AI. A chat exists once its first message is sent: until then the page is empty and nothing is
    # kept. Koog keeps each chat's messages in its own table on this device, named chat.messages.<chat id>, and the
    # page keeps its head beside it (record chat_head), so the chats are the chat_head tables. ai_session is the open
    # chat's id, "" while the page is empty; ai_title its name and ai_first what its user said first. ai_last_open is
    # the chat that was last open, kept on this device, "" for the empty page.
    state "ai_session" {
        value = ""
    }
    state "ai_title" {
        value = ""
    }
    state "ai_first" {
        value = ""
    }
    # A request's steps are kept as they happen, so one that was stopped, that failed or that the app closed under is in
    # the chat as far as it got. ai_unfinished is what the model is told about it when the next request starts: Koog
    # gives it as the result of each tool call that got none, and as words of the user's after them.
    state "ai_unfinished" {
        value = "[The request above did not finish: it was stopped, or it failed.]"
    }
    state "ai_last_open" {
        value = ""
        local = true
        key = "chat.ai.last_open"
    }
    state "chat_heads" {
        value = []
    }
    # A chat's name is written by the model, in a request of its own beside the first answer, as chat apps name a
    # chat (LibreChat: its own title request, started with the response). The chat's own model writes it, on the
    # provider the device picked; ai_title_system is what it is told; ai_title_new is the name it wrote for the chat
    # sent under ai_title_for.
    state "ai_title_system" {
        value = "Name a chat from the user's first message in it: what the user asks for, in at most six words. A message of a few words is its own name: for the message Play, answer Play. Never describe the message, never judge it, never answer it. Answer with the name only: no quotes, no full stop."
    }
    state "ai_title_new" {
        value = ""
    }
    state "ai_title_for" {
        value = ""
    }
    state "ai_title_got" {
        value = ""
    }
    state "ai_title_error" {
        value = ""
    }
    # The chats, newest first: [{ id, title, updated, first }]. The history dialog, the chat whose
    # menu is open, the chat being renamed with the name typed, and the chat asked to be deleted.
    state "ai_chats" {
        value = []
    }
    state "chat_names" {
        value = []
    }
    state "ai_history_open" {
        value = false
    }
    state "ai_chat_menu" {
        value = ""
    }
    state "ai_rename" {
        value = ""
    }
    state "ai_rename_text" {
        value = ""
    }
    state "ai_delete" {
        value = ""
    }
    # The name of the chat being deleted, said in the question.
    state "ai_delete_name" {
        value = ""
    }
    # A checkpoint is what one of the user's messages is undone to, in files on this device named after the chat and
    # the message's number. Its head is chat.checkpoint.<chat id>.<message number>, a text: the
    # first line is the size the chat's table had before the message, and each line after it is one file the AI
    # changed while it answered, as the file's size before the change (-1 when there was no such file), a tab and the
    # file's name. That file as it was is kept under the head's name, a dot and the line's number. The names never
    # start as a chat's table does: on the web, tables and files sit in one folder, and the chat list reads every name
    # that starts as a chat's. ai_point_file is the head the request under way has, ai_point_made whether that request
    # made it, and ai_failed_point whether a request that failed left one. ai_point_head, ai_point_lines,
    # ai_point_bytes and ai_point_known are a head being read: its name, its lines, bytes on their way to or from a
    # file, and whether a file is in it already. ai_undo is the number of the message Undo was asked for, 0 for none,
    # and ai_undo_text what that message said.
    state "ai_point_file" {
        value = ""
    }
    state "ai_point_made" {
        value = false
    }
    state "ai_point_size" {
        value = 0
    }
    state "ai_failed_point" {
        value = false
    }
    state "ai_point_head" {
        value = ""
    }
    state "ai_point_lines" {
        value = []
    }
    state "ai_point_bytes" {
        value = ""
    }
    state "ai_point_known" {
        value = false
    }
    state "ai_users" {
        value = 0
    }
    state "ai_asked" {
        value = ""
    }
    state "ai_ended" {
        value = true
    }
    state "ai_undo" {
        value = 0
    }
    state "ai_undo_text" {
        value = ""
    }
    state "ai_gone" {
        value = []
    }
    state "ai_gone_users" {
        value = 0
    }
    # ai_pinned is whether the reader is at the end of the talk, so the talk follows its newest line; ai_loaded is the
    # chat the talk was last laid out for; ai_copied is the answer whose words were just copied, -1 for none.
    state "ai_pinned" {
        value = true
    }
    state "ai_loaded" {
        value = ""
    }
    state "ai_copied" {
        value = -1
    }
    # ai_turns is the open chat's messages, Koog's own, read with role(), parts(), text(), tool(), args(), output() and is_error(); ai_items is the same drawn: [{ kind = "you" | "ai", text }] and, for the things the AI did between,
    # [{ kind = "steps", steps, count, failed }]. A command typed in the chat is [{ kind = "command", text }] and then what it
    # answered, [{ kind = "note", note, value }]. ai_open is the steps item whose list is open, -1 for none.
    state "ai_turns" {
        value = []
    }
    state "ai_items" {
        value = []
    }
    state "ai_open" {
        value = -1
    }
    # What is being typed, what was sent, whether the AI is at work, what it has done so far in this request (Koog's
    # events), its answer, and why the last request failed, "" when it did not.
    state "ai_text" {
        value = ""
    }
    state "ai_sent" {
        value = ""
    }
    state "ai_busy" {
        value = false
    }
    # While the AI works: ai_done is each step it has finished, by name, and ai_running the tool running now ("" while
    # the model decides). A step is named by its tool: ai_step_names when done, ai_step_running while it runs. Both
    # hold the name of the app's own text (Compose resources), which string() gives in the device's language where
    # the step is drawn.
    state "ai_done" {
        value = []
    }
    state "ai_running" {
        value = ""
    }
    state "ai_step_names" {
        value = { look = "page_chat_step_look", grammar = "page_chat_step_grammar", run = "page_chat_step_run", find = "page_chat_step_find", read = "page_chat_step_read", edit = "page_chat_step_edit", write = "page_chat_step_write", see = "page_chat_step_see", press = "page_chat_step_press", drag = "page_chat_step_drag", type = "page_chat_step_type" }
    }
    state "ai_step_running" {
        value = { look = "page_chat_running_look", grammar = "page_chat_running_grammar", run = "page_chat_running_run", find = "page_chat_running_find", read = "page_chat_running_read", edit = "page_chat_running_edit", write = "page_chat_running_write", see = "page_chat_running_see", press = "page_chat_running_press", drag = "page_chat_running_drag", type = "page_chat_running_type" }
    }
    state "ai_answer" {
        value = ""
    }
    # The answer being written: ai_chunks is the flow its pieces are emitted into as the model streams them, a new one
    # for each request and "" before the first; ai_streaming is whether a piece of this request's answer has come.
    state "ai_chunks" {
        value = ""
    }
    state "ai_streaming" {
        value = false
    }
    state "ai_error" {
        value = ""
    }
    # The commands typed in this chat since it was opened ("/help", "/set key value" and the like), each with what it
    # answered: [{ after, line, note, value }]. after is how many of ai_turns were there when it was typed, so ai_load
    # draws it at that place in the talk; line is the command as shown (never a setting's value); note is the name of
    # the app's own text for the answer and value what that text speaks of (the key kept, the command not known).
    # ai_command is the one being run, and ai_turn_at counts the turns as ai_load lays them out.
    state "ai_commands" {
        value = []
    }
    state "ai_command" {
        value = { after = 0, line = "", note = "", value = "" }
    }
    state "ai_turn_at" {
        value = 0
    }
    # True when a request was sent with no key kept for its provider: the error then says how to keep one. Set when
    # a request starts and when /set keeps a setting.
    state "ai_no_key" {
        value = false
    }

    # The model's three tools, each one ability of the reader.
    steps "ai_tool_look" {
        call {
            name = "page.look"
            detail = has(ai_args, "detail") ? get(ai_args, "detail") : ""
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    steps "ai_tool_run" {
        call {
            name = "page.run"
            hcl = has(ai_args, "hcl") ? get(ai_args, "hcl") : ""
            into = "ai_result"
        }
    }
    steps "ai_tool_grammar" {
        call {
            name = "reader.grammar"
            of = has(ai_args, "name") ? get(ai_args, "name") : ""
            into = "ai_result"
        }
    }

    # see: the open page as this screen draws it, handed to the model as a picture.
    steps "ai_tool_see" {
        call {
            name = "page.picture"
            into = "ai_picture"
        }
    }
    # press, type and drag: a hand on the page's controls. Each runs the event that starts at the line the model gives, as
    # look gave it, through page.fire, and answers with what page.fire says: the states that changed, or why not.
    steps "ai_tool_press" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = has(ai_args, "x") ? { tap_x = number(get(ai_args, "x")), tap_y = has(ai_args, "y") ? number(get(ai_args, "y")) : 0 } : has(ai_args, "value") ? { it = number(get(ai_args, "value")) == null ? get(ai_args, "value") : number(get(ai_args, "value")) } : {}
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    # A finger's drag runs the control's on_drag_start, its on_drag with the move, and its on_drag_end: so does this, the
    # start and the end only when the control has them (page.fire answers "" for an event the control has not).
    steps "ai_tool_drag" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            event = "on_drag_start"
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_fired"
        }
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = { delta_x = has(ai_args, "delta_x") ? number(get(ai_args, "delta_x")) : 0, delta_y = has(ai_args, "delta_y") ? number(get(ai_args, "delta_y")) : 0 }
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
        set {
            name = "ai_result"
            value = ai_fired == "" ? ai_result : "${ai_fired}\n${ai_result}"
        }
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            event = "on_drag_end"
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_fired"
        }
        set {
            name = "ai_result"
            value = ai_fired == "" ? ai_result : "${ai_result}\n${ai_fired}"
        }
        set {
            name = "ai_fired"
            value = ""
        }
    }
    steps "ai_tool_type" {
        call {
            name = "page.fire"
            line = number(get(ai_args, "line"))
            rows = has(ai_args, "rows") && get(ai_args, "rows") != "" ? split(get(ai_args, "rows"), ",") : []
            values = { it = get(ai_args, "text") }
            screen = has(ai_args, "screen") ? get(ai_args, "screen") : ""
            into = "ai_result"
        }
    }
    # The model's four file tools, each written with the reader's own file calls and text functions.
    # find: the lines of a file that hold a text, each with its number; the first 40, and how many more there are.
    steps "ai_tool_find" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_lines"
                    value = split(ai_file_bytes, "\n")
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
                set {
                    name = "ai_file_found"
                    value = 0
                }
                for {
                    over = range(0, size(ai_file_lines))
                    as = "n"
                    if {
                        when = contains(ai_file_lines[n], get(ai_args, "text"))
                        if {
                            when = ai_file_found < 40
                            set {
                                name = "ai_file_text"
                                value = "${ai_file_text}${n + 1}: ${ai_file_lines[n]}\n"
                            }
                        }
                        set {
                            name = "ai_file_found"
                            value = ai_file_found + 1
                        }
                    }
                }
                set {
                    name = "ai_result"
                    value = ai_file_found == 0 ? "no line of ${ai_file_name} holds that text" : (ai_file_found > 40 ? "${ai_file_text}and ${ai_file_found - 40} more lines hold it" : ai_file_text)
                }
                set {
                    name = "ai_file_lines"
                    value = []
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
            }
        }
    }
    # read: lines of a file, each with its number, from one line on.
    steps "ai_tool_read" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_lines"
                    value = split(ai_file_bytes, "\n")
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_from"
                    value = max(1, has(ai_args, "from") && number(get(ai_args, "from")) != null ? number(get(ai_args, "from")) : 1)
                }
                set {
                    name = "ai_file_to"
                    value = min(size(ai_file_lines), ai_file_from - 1 + min(400, has(ai_args, "count") && number(get(ai_args, "count")) != null ? number(get(ai_args, "count")) : 200))
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
                for {
                    over = range(ai_file_from - 1, ai_file_to)
                    as = "n"
                    set {
                        name = "ai_file_text"
                        value = "${ai_file_text}${n + 1}: ${ai_file_lines[n]}\n"
                    }
                }
                set {
                    name = "ai_result"
                    value = "${ai_file_text}lines ${ai_file_from} to ${ai_file_to} of ${size(ai_file_lines)} in ${ai_file_name}"
                }
                set {
                    name = "ai_file_lines"
                    value = []
                }
                set {
                    name = "ai_file_text"
                    value = ""
                }
            }
        }
    }
    # edit: one exact piece of a file gives way to a new text. The old text must be there exactly once.
    steps "ai_tool_edit" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        call {
            name = "file.size"
            file = ai_file_name
            into = "ai_file_size"
        }
        if {
            when = ai_file_size < 0
            set {
                name = "ai_result"
                value = "error: this device keeps no file named ${ai_file_name}"
            }
            else {
                call {
                    name = "file.read"
                    file = ai_file_name
                    at = 0
                    count = ai_file_size
                    into = "ai_file_bytes"
                }
                set {
                    name = "ai_file_text"
                    value = bytes_text(ai_file_bytes, 0, ai_file_size)
                }
                set {
                    name = "ai_file_bytes"
                    value = ""
                }
                set {
                    name = "ai_file_found"
                    value = !has(ai_args, "old") || get(ai_args, "old") == "" ? 0 : size(split(ai_file_text, get(ai_args, "old"))) - 1
                }
                if {
                    when = ai_file_found == 1
                    set {
                        name = "ai_file_text"
                        value = replace(ai_file_text, get(ai_args, "old"), has(ai_args, "new") ? get(ai_args, "new") : "")
                    }
                    run {
                        steps = "ai_file_keep"
                    }
                    else {
                        set {
                            name = "ai_result"
                            value = ai_file_found == 0 ? "error: nothing was written: the old text is not in ${ai_file_name}. It must match exactly, spaces and line ends too, with no line numbers." : "error: nothing was written: the old text is in ${ai_file_name} ${ai_file_found} times. Give more of the text around the one you mean."
                        }
                        set {
                            name = "ai_file_text"
                            value = ""
                        }
                    }
                }
            }
        }
    }
    # write: a whole file is kept.
    steps "ai_tool_write" {
        set {
            name = "ai_file_name"
            value = has(ai_args, "file") ? get(ai_args, "file") : ""
        }
        set {
            name = "ai_file_text"
            value = has(ai_args, "text") ? get(ai_args, "text") : ""
        }
        run {
            steps = "ai_file_keep"
        }
    }
    # ai_file_text is kept as the file ai_file_name. A .hcl text is checked first: one that is not a page this reader
    # can open is not written, and the model gets why. The file is removed and written anew, so nothing of a longer
    # old text is left behind it. When the file is this page's own, the page shows it at once and keeps its values.
    steps "ai_file_keep" {
        set {
            name = "ai_file_check"
            value = ""
        }
        if {
            when = ends_with(ai_file_name, ".hcl")
            call {
                name = "hcl.check"
                text = ai_file_text
                into = "ai_file_check"
            }
        }
        if {
            when = ai_file_check != ""
            set {
                name = "ai_result"
                value = "error: nothing was written: ${ai_file_check}"
            }
            else {
                # The file as it is now goes into the checkpoint of the message being answered, the first time that
                # message changes it, before anything is written: Undo puts it back. The file's bytes are kept
                # first and its line in the head after them, so a line always has its file.
                if {
                    when = ai_point_file != ""
                    call {
                        name = "file.size"
                        file = ai_point_file
                        into = "ai_point_size"
                    }
                    call {
                        name = "file.read"
                        file = ai_point_file
                        at = 0
                        count = max(0, ai_point_size)
                        into = "ai_point_bytes"
                    }
                    set {
                        name = "ai_point_lines"
                        value = split(ai_point_bytes, "\n")
                    }
                    set {
                        name = "ai_point_known"
                        value = false
                    }
                    for {
                        over = range(1, size(ai_point_lines))
                        as = "k"
                        if {
                            when = last(split(ai_point_lines[k], "\t")) == ai_file_name
                            set {
                                name = "ai_point_known"
                                value = true
                            }
                        }
                    }
                    if {
                        when = !ai_point_known
                        call {
                            name = "file.size"
                            file = ai_file_name
                            into = "ai_point_size"
                        }
                        if {
                            when = ai_point_size > 0
                            call {
                                name = "file.read"
                                file = ai_file_name
                                at = 0
                                count = ai_point_size
                                into = "ai_point_bytes"
                            }
                            call {
                                name = "file.delete"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                            }
                            call {
                                name = "file.write"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                                at = 0
                                body = ai_point_bytes
                            }
                            call {
                                name = "file.close"
                                file = "${ai_point_file}.${size(ai_point_lines)}"
                            }
                        }
                        call {
                            name = "file.append"
                            file = ai_point_file
                            body = "\n${ai_point_size}\t${ai_file_name}"
                        }
                    }
                    set {
                        name = "ai_point_bytes"
                        value = ""
                    }
                    set {
                        name = "ai_point_lines"
                        value = []
                    }
                }
                call {
                    name = "file.delete"
                    file = ai_file_name
                }
                call {
                    name = "file.write"
                    file = ai_file_name
                    at = 0
                    body = ai_file_text
                }
                call {
                    name = "file.close"
                    file = ai_file_name
                }
                set {
                    name = "ai_result"
                    value = "ok: ${ai_file_name} is written"
                }
                # A page's file that was kept is read again wherever that page is open, this page or another one.
                if {
                    when = ends_with(ai_file_name, ".hcl")
                    reload {
                        screen = substr(ai_file_name, 0, len(ai_file_name) - 4)
                    }
                    set {
                        name = "ai_result"
                        value = "ok: ${ai_file_name} is written, and where its page is open it shows the new text"
                    }
                }
            }
        }
        set {
            name = "ai_file_text"
            value = ""
        }
    }
    # The chat that was last open is opened again, when it is still kept; else the page is empty.
    steps "ai_open_last" {
        set {
            name = "ai_session"
            value = ai_last_open
        }
        set {
            name = "ai_error"
            value = ""
        }
        if {
            when = ai_session != ""
            call {
                name = "table.read"
                table = "chat.chat_head.${ai_session}"
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
            if {
                when = size(chat_heads) == 0
                set {
                    name = "ai_session"
                    value = ""
                }
            }
        }
        run {
            steps = "ai_load"
        }
    }
    # The chats are found by the names of their chat_head tables and listed newest first.
    steps "ai_history" {
        call {
            name = "table.list"
            prefix = "chat.chat_head."
            into = "chat_names"
        }
        set {
            name = "ai_chats"
            value = []
        }
        for {
            over = chat_names
            as = "chat_name"
            call {
                name = "table.read"
                table = chat_name
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
            if {
                when = size(chat_heads) > 0
                set {
                    name = "ai_chats"
                    value = append(ai_chats, { id = replace(chat_name, "chat.chat_head.", ""), title = chat_heads[0].title, updated = chat_heads[0].updated, first = chat_heads[0].first })
                }
            }
        }
        set {
            name = "ai_chats"
            value = reverse(sort_by(ai_chats, "updated"))
        }
    }
    # The model writes the name of the chat being started, from its first message. The name goes into the chat's
    # head when it comes, while that chat is still the open one.
    steps "ai_name" {
        set {
            name = "ai_title_for"
            value = ai_session
        }
        set {
            name = "ai_title_new"
            value = ""
        }
        set {
            name = "ai_title_error"
            value = ""
        }
        call {
            name = "koog.agent.run"
            provider = ai_model.format
            url = ai_model.url
            # The key is the device's own, kept under the provider's name: it is read here, when the call is made,
            # and is never held in a state of the page.
            key = kept("${ai_model.name}.key")
            # Anthropic lets a page in a browser call it only when the request carries this header.
            headers = ai_model.format == "anthropic" ? { "anthropic-dangerous-direct-browser-access" = "true" } : null
            model = ai_model.model
            context_length = number(ai_model.context_length)
            max_output_tokens = number(ai_model.max_output_tokens)
            system = ai_title_system
            system_cache = false
            max_agent_iterations = 5
            tools = []
            input = ai_sent
            error_into = "ai_title_error"
            into = "ai_title_got"
        }
        if {
            when = ai_title_got != ""
            set {
                name = "ai_title_new"
                value = ai_title_got
            }
            if {
                when = ai_session == ai_title_for
                call {
                    name = "table.write"
                    table = "chat.chat_head.${ai_session}"
                    as = "chat_head"
                    row = 1
                    set = { title = ai_title_new }
                }
                set {
                    name = "ai_title"
                    value = ai_title_new
                }
            }
        }
    }
    # The open chat is read from the device and laid out for drawing: what the AI did between two
    # messages is gathered into one steps item.
    steps "ai_load" {
        if {
            when = ai_loaded != ai_session
            set {
                name = "ai_pinned"
                value = true
            }
            set {
                name = "ai_loaded"
                value = ai_session
            }
            # Another chat: the commands typed in the one before are not its own.
            set {
                name = "ai_commands"
                value = []
            }
        }
        set {
            name = "ai_turns"
            value = []
        }
        set {
            name = "chat_heads"
            value = []
        }
        if {
            when = ai_session != ""
            call {
                name = "koog.chat_history_provider.load"
                table = "chat.messages.${ai_session}"
                conversation_id = ai_session
                into = "ai_turns"
            }
            call {
                name = "table.read"
                table = "chat.chat_head.${ai_session}"
                at = 0
                count = 512
                as = "chat_head"
                into = "chat_heads"
            }
        }
        set {
            name = "ai_title"
            value = size(chat_heads) == 0 ? "" : chat_heads[0].title
        }
        set {
            name = "ai_first"
            value = size(chat_heads) == 0 ? "" : chat_heads[0].first
        }
        set {
            name = "ai_items"
            value = []
        }
        set {
            name = "ai_users"
            value = 0
        }
        set {
            name = "ai_ended"
            value = true
        }
        set {
            name = "ai_turn_at"
            value = 0
        }
        for {
            over = ai_turns
            as = "turn"
            # A command typed when the talk was this long is drawn here: the line as typed, then what it answered.
            # The left-to-right mark (U+200E) before the line keeps its "/" in front in a right-to-left language.
            for {
                over = ai_commands
                as = "typed"
                if {
                    when = typed.after == ai_turn_at
                    set {
                        name = "ai_items"
                        value = append(append(ai_items, { kind = "command", text = "‎${typed.line}" }), { kind = "note", note = typed.note, value = typed.value })
                    }
                }
            }
            set {
                name = "ai_turn_at"
                value = ai_turn_at + 1
            }
            # A request has ended when the model's last message calls no tool.
            if {
                when = role(turn) == "Assistant"
                set {
                    name = "ai_ended"
                    value = true
                }
            }
            for {
                over = parts(turn)
                as = "part"
                # What the model was told about a request that did not finish is not the user's own words: it is not drawn.
                if {
                    when = role(turn) == "User" && text(part) != null && text(part) != ai_unfinished
                    set {
                        name = "ai_users"
                        value = ai_users + 1
                    }
                    set {
                        name = "ai_asked"
                        value = text(part)
                    }
                    set {
                        name = "ai_items"
                        value = append(ai_items, { kind = "you", text = text(part) })
                    }
                    set {
                        name = "ai_ended"
                        value = false
                    }
                }
                # A request that did not finish is not counted: the message after it takes its number, and so the
                # checkpoint it made, and Undo goes back to before the first try.
                if {
                    when = role(turn) == "User" && text(part) == ai_unfinished
                    set {
                        name = "ai_users"
                        value = ai_users - 1
                    }
                    set {
                        name = "ai_ended"
                        value = true
                    }
                }
                # An answer knows which of the user's messages it answers, by number and by what it said.
                if {
                    when = role(turn) == "Assistant" && text(part) != null
                    set {
                        name = "ai_items"
                        value = append(ai_items, { kind = "ai", text = text(part), message = ai_users, asked = ai_asked, undo = false })
                    }
                }
                if {
                    when = tool(part) != null
                    if {
                        when = size(ai_items) == 0 || last(ai_items).kind != "steps"
                        set {
                            name = "ai_items"
                            value = append(ai_items, { kind = "steps", steps = [], count = 0, failed = 0 })
                        }
                    }
                    if {
                        when = args(part) != null
                        set {
                            name = "ai_items"
                            value = set_at(ai_items, size(ai_items) - 1, put(last(ai_items), "count", last(ai_items).count + 1))
                        }
                        set {
                            name = "ai_ended"
                            value = false
                        }
                    }
                    # A step is named by its tool, once its result is known.
                    if {
                        when = output(part) != null
                        if {
                            when = is_error(part) || starts_with(output(part), "error")
                            set {
                                name = "ai_items"
                                value = set_at(ai_items, size(ai_items) - 1, put(put(last(ai_items), "steps", append(last(ai_items).steps, "page_chat_step_failed")), "failed", last(ai_items).failed + 1))
                            }
                            else {
                                set {
                                    name = "ai_items"
                                    value = set_at(ai_items, size(ai_items) - 1, put(last(ai_items), "steps", append(last(ai_items).steps, get(ai_step_names, tool(part)))))
                                }
                            }
                        }
                    }
                }
            }
        }
        # A step that got no result did not finish: it is drawn as a failed one, which is what the model is told of it.
        if {
            when = size(ai_items) > 0 && last(ai_items).kind == "steps"
            for {
                over = range(size(last(ai_items).steps), last(ai_items).count)
                as = "unanswered"
                set {
                    name = "ai_items"
                    value = set_at(ai_items, size(ai_items) - 1, put(put(last(ai_items), "steps", append(last(ai_items).steps, "page_chat_step_failed")), "failed", last(ai_items).failed + 1))
                }
            }
        }
        # The same for a request at the talk's end that did not finish, which the model has not been told about yet.
        if {
            when = !ai_ended && ai_users > 0
            set {
                name = "ai_users"
                value = ai_users - 1
            }
        }
        # Undo is offered under the last answer to a message that has a checkpoint.
        for {
            over = range(0, size(ai_items))
            as = "i"
            if {
                when = ai_items[i].kind == "ai"
                if {
                    when = i == size(ai_items) - 1 ? true : (ai_items[i + 1].kind == "you" || ai_items[i + 1].kind == "command")
                    call {
                        name = "file.size"
                        file = "chat.checkpoint.${ai_session}.${ai_items[i].message}"
                        into = "ai_point_size"
                    }
                    if {
                        when = ai_point_size > 0
                        set {
                            name = "ai_items"
                            value = set_at(ai_items, i, put(ai_items[i], "undo", true))
                        }
                    }
                }
            }
        }
        # The commands typed after the talk's last message come last.
        for {
            over = ai_commands
            as = "typed"
            if {
                when = typed.after >= ai_turn_at
                set {
                    name = "ai_items"
                    value = append(append(ai_items, { kind = "command", text = "‎${typed.line}" }), { kind = "note", note = typed.note, value = typed.value })
                }
            }
        }
    }
    # The mark that an answer was copied shows for two seconds.
    steps "ai_copied_done" {
        wait {
            millis = 2000
        }
        set {
            name = "ai_copied"
            value = -1
        }
    }
    # Undo, as restoring a checkpoint does: everything is put back as it was before message ai_undo, and the
    # checkpoints from that message on are removed.
    steps "ai_restore" {
        # The chat's table is cut to the size it had before that message: the first line of the checkpoint's head.
        set {
            name = "ai_point_head"
            value = "chat.checkpoint.${ai_session}.${ai_undo}"
        }
        call {
            name = "file.size"
            file = ai_point_head
            into = "ai_point_size"
        }
        if {
            when = ai_point_size > 0 && ai_session != ""
            call {
                name = "file.read"
                file = ai_point_head
                at = 0
                count = ai_point_size
                into = "ai_point_bytes"
            }
            call {
                name = "table.cut"
                table = "chat.messages.${ai_session}"
                size = number(first(split(ai_point_bytes, "\n")))
            }
        }
        # The files the AI changed are put back, the newest message's first and that message's last, so each file ends
        # as it was before that message: one that was not there is removed, one that was is written as it was, and a
        # page whose file it is shows it at once wherever it is open. Each checkpoint is removed as it is put back.
        set {
            name = "ai_point_known"
            value = false
        }
        for {
            over = range(0, ai_users + 2 - ai_undo)
            as = "back"
            set {
                name = "ai_point_head"
                value = "chat.checkpoint.${ai_session}.${ai_users + 1 - back}"
            }
            call {
                name = "file.size"
                file = ai_point_head
                into = "ai_point_size"
            }
            if {
                when = ai_point_size > 0
                call {
                    name = "file.read"
                    file = ai_point_head
                    at = 0
                    count = ai_point_size
                    into = "ai_point_bytes"
                }
                set {
                    name = "ai_point_lines"
                    value = split(ai_point_bytes, "\n")
                }
                for {
                    over = range(1, size(ai_point_lines))
                    as = "k"
                    set {
                        name = "ai_file_name"
                        value = last(split(ai_point_lines[k], "\t"))
                    }
                    set {
                        name = "ai_point_size"
                        value = number(first(split(ai_point_lines[k], "\t")))
                    }
                    call {
                        name = "file.delete"
                        file = ai_file_name
                    }
                    if {
                        when = ai_point_size >= 0
                        set {
                            name = "ai_point_bytes"
                            value = ""
                        }
                        if {
                            when = ai_point_size > 0
                            call {
                                name = "file.read"
                                file = "${ai_point_head}.${k}"
                                at = 0
                                count = ai_point_size
                                into = "ai_point_bytes"
                            }
                        }
                        call {
                            name = "file.write"
                            file = ai_file_name
                            at = 0
                            body = ai_point_bytes
                        }
                        call {
                            name = "file.close"
                            file = ai_file_name
                        }
                        if {
                            when = ends_with(ai_file_name, ".hcl")
                            reload {
                                screen = substr(ai_file_name, 0, len(ai_file_name) - 4)
                            }
                        }
                    }
                    call {
                        name = "file.delete"
                        file = "${ai_point_head}.${k}"
                    }
                }
                call {
                    name = "file.delete"
                    file = ai_point_head
                }
            }
        }
        set {
            name = "ai_point_bytes"
            value = ""
        }
        set {
            name = "ai_point_lines"
            value = []
        }
        set {
            name = "ai_file_name"
            value = ""
        }
        set {
            name = "ai_failed_point"
            value = false
        }
        set {
            name = "ai_undo"
            value = 0
        }
        # A chat cut back to nothing is no chat: its tables are removed and the page is empty.
        if {
            when = ai_session != ""
            call {
                name = "table.size"
                table = "chat.messages.${ai_session}"
                into = "ai_point_size"
            }
            if {
                when = ai_point_size == 0
                call {
                    name = "table.delete"
                    table = "chat.messages.${ai_session}"
                }
                call {
                    name = "table.delete"
                    table = "chat.chat_head.${ai_session}"
                }
                set {
                    name = "ai_session"
                    value = ""
                }
                set {
                    name = "ai_last_open"
                    value = ""
                }
            }
        }
        run {
            steps = "ai_load"
        }
    }
    # Koog's hook for each frame of the answer being written: a frame with text is one more piece of the answer, put
    # into the flow the Markdown part draws from. Only sets, so the reader runs it for a frame without making anything.
    # Koog's tool events, as they happen: the tool starting is the one running now; one that ended is a step done, by
    # its tool's name, or a failed step when Koog says it failed or its result is an error.
    steps "ai_tool_starting" {
        set {
            name = "ai_running"
            value = tool_name
        }
    }
    steps "ai_tool_completed" {
        set {
            name = "ai_done"
            value = append(ai_done, starts_with(str(tool_result), "error") ? "page_chat_step_failed" : get(ai_step_names, tool_name))
        }
        set {
            name = "ai_running"
            value = ""
        }
    }
    steps "ai_tool_failed" {
        set {
            name = "ai_done"
            value = append(ai_done, "page_chat_step_failed")
        }
        set {
            name = "ai_running"
            value = ""
        }
    }
    steps "ai_frame" {
        if {
            when = it != null
            set {
                name = "ai_streaming"
                value = try_emit(ai_chunks, it)
            }
        }
    }
    # What was typed is sent: the request runs in the background, so Stop can end it. A line that starts with "/" is a
    # command and never a message: nothing of it is sent to the model or kept with the talk on the device. It is shown
    # in the chat as typed, with what it answered under it, until the chat is closed (ai_commands). "/help" lists the
    # commands. "/set key value" keeps that setting on this device, where kept(key) reads it: the key is the first word
    # after /set and the value all that follows it, and the value is never shown in the chat. A /set that lacks one of
    # them, and any other command, changes nothing and stays in the box to be mended.
    steps "ai_ask" {
        if {
            when = starts_with(trim(ai_text), "/")
            set {
                name = "ai_command"
                value = { after = size(ai_turns), line = split(trim(ai_text), " ")[0], note = "page_chat_unknown_command", value = split(trim(ai_text), " ")[0] }
            }
            if {
                when = ai_command.line == "/help"
                set {
                    name = "ai_command"
                    value = put(ai_command, "note", "page_chat_help")
                }
                set {
                    name = "ai_text"
                    value = ""
                }
            }
            if {
                when = ai_command.line == "/set"
                set {
                    name = "ai_command"
                    value = put(ai_command, "note", "page_chat_set_use")
                }
                if {
                    when = size(split(trim(ai_text), " ")) >= 3 && split(trim(ai_text), " ")[1] != ""
                    call {
                        name = "kv.set"
                        key = split(trim(ai_text), " ")[1]
                        value = trim(substr(trim(ai_text), size("/set ") + size(split(trim(ai_text), " ")[1]), size(trim(ai_text))))
                    }
                    # The provider a request goes to, worked out from what the device keeps now: its name (the setting provider,
                    # anthropic with none kept), then each of its five values, the kept one first and this page's own for that name
                    # after it. ai_no_key says no key is kept for it.
                    set {
                        name = "ai_model"
                        value = put(ai_model, "name", kept("provider") == "" ? "anthropic" : kept("provider"))
                    }
                    set {
                        name = "ai_model"
                        value = put(has(ai_providers, ai_model.name) ? get(ai_providers, ai_model.name) : { format = "", url = "", model = "", context_length = "", max_output_tokens = "" }, "name", ai_model.name)
                    }
                    set {
                        name = "ai_model"
                        value = { name = ai_model.name, format = kept("${ai_model.name}.format") == "" ? ai_model.format : kept("${ai_model.name}.format"), url = kept("${ai_model.name}.url") == "" ? ai_model.url : kept("${ai_model.name}.url"), model = kept("${ai_model.name}.model") == "" ? ai_model.model : kept("${ai_model.name}.model"), context_length = kept("${ai_model.name}.context_length") == "" ? ai_model.context_length : kept("${ai_model.name}.context_length"), max_output_tokens = kept("${ai_model.name}.max_output_tokens") == "" ? ai_model.max_output_tokens : kept("${ai_model.name}.max_output_tokens") }
                    }
                    set {
                        name = "ai_no_key"
                        value = kept("${ai_model.name}.key") == ""
                    }
                    set {
                        name = "ai_command"
                        value = put(put(ai_command, "note", "page_chat_kept"), "value", split(trim(ai_text), " ")[1])
                    }
                    set {
                        name = "ai_command"
                        value = put(ai_command, "line", "/set ${ai_command.value}")
                    }
                    set {
                        name = "ai_text"
                        value = ""
                    }
                }
            }
            set {
                name = "ai_commands"
                value = append(ai_commands, ai_command)
            }
            # The left-to-right mark (U+200E) before the line keeps its "/" in front in a right-to-left language.
            set {
                name = "ai_items"
                value = append(append(ai_items, { kind = "command", text = "‎${ai_command.line}" }), { kind = "note", note = ai_command.note, value = ai_command.value })
            }
            set {
                name = "ai_pinned"
                value = true
            }
        }
        if {
            when = !blank(ai_text) && !ai_busy && !starts_with(trim(ai_text), "/")
            set {
                name = "ai_pinned"
                value = true
            }
            set {
                name = "ai_sent"
                value = ai_text
            }
            set {
                name = "ai_text"
                value = ""
            }
            launch {
                name = "chat_ai"
                steps = "ai_send"
            }
        }
    }
    # One request to the model, as Koog's agent: it looks at this page and changes it with the tools until it has
    # done what was asked. Koog keeps the talk in the device's table as it goes and tries a failed call again; a request
    # that still fails says why in ai_error. What it did is kept as far as it got, and it can be sent again.
    steps "ai_send" {
        set {
            name = "ai_busy"
            value = true
        }
        # The provider a request goes to, worked out from what the device keeps now: its name (the setting provider,
        # anthropic with none kept), then each of its five values, the kept one first and this page's own for that name
        # after it. ai_no_key says no key is kept for it.
        set {
            name = "ai_model"
            value = put(ai_model, "name", kept("provider") == "" ? "anthropic" : kept("provider"))
        }
        set {
            name = "ai_model"
            value = put(has(ai_providers, ai_model.name) ? get(ai_providers, ai_model.name) : { format = "", url = "", model = "", context_length = "", max_output_tokens = "" }, "name", ai_model.name)
        }
        set {
            name = "ai_model"
            value = { name = ai_model.name, format = kept("${ai_model.name}.format") == "" ? ai_model.format : kept("${ai_model.name}.format"), url = kept("${ai_model.name}.url") == "" ? ai_model.url : kept("${ai_model.name}.url"), model = kept("${ai_model.name}.model") == "" ? ai_model.model : kept("${ai_model.name}.model"), context_length = kept("${ai_model.name}.context_length") == "" ? ai_model.context_length : kept("${ai_model.name}.context_length"), max_output_tokens = kept("${ai_model.name}.max_output_tokens") == "" ? ai_model.max_output_tokens : kept("${ai_model.name}.max_output_tokens") }
        }
        set {
            name = "ai_no_key"
            value = kept("${ai_model.name}.key") == ""
        }
        set {
            name = "ai_error"
            value = ""
        }
        set {
            name = "ai_done"
            value = []
        }
        set {
            name = "ai_running"
            value = ""
        }
        set {
            name = "ai_chunks"
            value = mutable_shared_flow(100000)
        }
        set {
            name = "ai_streaming"
            value = false
        }
        # A first message starts a chat: it gets a new id and its head at once, so it is the open chat from now on,
        # whatever becomes of the request. Its name is asked for beside it.
        if {
            when = ai_session == ""
            set {
                name = "ai_session"
                value = uuid()
            }
            set {
                name = "ai_loaded"
                value = ai_session
            }
            set {
                name = "ai_title"
                value = ""
            }
            set {
                name = "ai_first"
                value = ai_sent
            }
            set {
                name = "ai_last_open"
                value = ai_session
            }
            call {
                name = "table.write"
                table = "chat.chat_head.${ai_session}"
                as = "chat_head"
                row = 1
                body = record("chat_head", { title = ai_title, first = ai_first, updated = now() })
            }
            launch {
                name = "chat_ai_title"
                steps = "ai_name"
            }
        }
        # A checkpoint, as an editor that works with an AI keeps one before each request: its head, holding the size the
        # chat's table has now, before this message is in it. A request sent again after it failed keeps the checkpoint
        # it has, so Undo goes back to before the first try.
        set {
            name = "ai_point_made"
            value = false
        }
        set {
            name = "ai_failed_point"
            value = false
        }
        set {
            name = "ai_point_file"
            value = "chat.checkpoint.${ai_session}.${ai_users + 1}"
        }
        call {
            name = "file.size"
            file = ai_point_file
            into = "ai_point_size"
        }
        if {
            when = ai_point_size <= 0
            call {
                name = "table.size"
                table = "chat.messages.${ai_session}"
                into = "ai_point_size"
            }
            call {
                name = "file.delete"
                file = ai_point_file
            }
            call {
                name = "file.write"
                file = ai_point_file
                at = 0
                body = "${max(0, ai_point_size)}"
            }
            call {
                name = "file.close"
                file = ai_point_file
            }
            set {
                name = "ai_point_made"
                value = true
            }
        }
        call {
            name = "reader.grammar"
            into = "ai_names"
        }
        call {
            name = "koog.agent.run"
            provider = ai_model.format
            url = ai_model.url
            # The key is the device's own, kept under the provider's name: it is read here, when the call is made,
            # and is never held in a state of the page.
            key = kept("${ai_model.name}.key")
            # Anthropic lets a page in a browser call it only when the request carries this header.
            headers = ai_model.format == "anthropic" ? { "anthropic-dangerous-direct-browser-access" = "true" } : null
            model = ai_model.model
            context_length = number(ai_model.context_length)
            max_output_tokens = number(ai_model.max_output_tokens)
            system = "${ai_system}\nThe reader's names.\n${ai_names}"
            # Prompt caching is asked for as Anthropic takes it (Koog's AnthropicParams), so of Anthropic only.
            system_cache = ai_model.format == "anthropic"
            cache_control = ai_model.format == "anthropic" ? "Default" : null
            tools = ai_tools
            input = ai_sent
            session = ai_session
            chat_memory = { table = "chat.messages.${ai_session}", unfinished = ai_unfinished }
            retry = { max_attempts = 3 }
            streaming = true
            on_llm_streaming_frame_received = "ai_frame"
            on_tool_call_starting = "ai_tool_starting"
            on_tool_call_completed = "ai_tool_completed"
            on_tool_call_failed = "ai_tool_failed"
            error_into = "ai_error"
            into = "ai_answer"
        }
        set {
            name = "ai_point_size"
            value = 0
        }
        # A checkpoint with nothing to put back is removed: its head names no file. A request that
        # failed after it changed something keeps its checkpoint, and Undo is offered beside Retry.
        if {
            when = ai_point_size <= 0
            call {
                name = "file.size"
                file = ai_point_file
                into = "ai_point_size"
            }
            call {
                name = "file.read"
                file = ai_point_file
                at = 0
                count = max(0, ai_point_size)
                into = "ai_point_bytes"
            }
            if {
                when = size(split(ai_point_bytes, "\n")) == 1
                call {
                    name = "file.delete"
                    file = ai_point_file
                }
            }
            set {
                name = "ai_point_bytes"
                value = ""
            }
        }
        call {
            name = "file.size"
            file = ai_point_file
            into = "ai_point_size"
        }
        set {
            name = "ai_failed_point"
            value = ai_error != "" && ai_point_size > 0
        }
        # An answered chat's head is written: its name, what was said first, and now as when it was last answered.
        if {
            when = ai_error == "" && ai_session != ""
            call {
                name = "table.write"
                table = "chat.chat_head.${ai_session}"
                as = "chat_head"
                row = 1
                body = record("chat_head", { title = ai_title, first = ai_first, updated = now() })
            }
        }
        run {
            steps = "ai_load"
        }
        set {
            name = "ai_busy"
            value = false
        }
    }

    load {
        run {
            steps = "ai_open_last"
        }
    }

    scaffold {
        fill_max_size = true
        # The header is Material's top bar. Its title is the open chat's name ("New chat" while the page is empty; what
        # was said first while the model has not named it), or "Chats" while the chats are listed. Back closes the list
        # of chats; the earlier chats and a new chat are the bar's actions.
        top_app_bar {
            title = ai_history_open ? string("page_chat_chats") : (ai_session == "" ? string("page_chat_new") : (ai_title != "" ? ai_title : ai_first))
            navigation {
                if {
                    when = ai_history_open
                    icon_button {
                        icon = "ArrowBack"
                        description = string("page_chat_back")
                        content_color = "on_surface_variant"
                        on_click {
                            set {
                                name = "ai_history_open"
                                value = false
                            }
                        }
                    }
                }
            }
            actions {
                if {
                    when = !ai_history_open
                    icon_button {
                        icon = "History"
                        description = string("page_chat_history")
                        content_color = "on_surface_variant"
                        enabled = !ai_busy
                        on_click {
                            run {
                                steps = "ai_history"
                            }
                            set {
                                name = "ai_history_open"
                                value = true
                            }
                        }
                    }
                    # A new chat: the page is emptied. The chat that was open is kept; nothing new exists until
                    # a first message is sent.
                    icon_button {
                        icon = "Add"
                        description = string("page_chat_new")
                        content_color = "on_surface_variant"
                        enabled = ai_session != "" && !ai_busy
                        on_click {
                            set {
                                name = "ai_session"
                                value = ""
                            }
                            set {
                                name = "ai_error"
                                value = ""
                            }
                            set {
                                name = "ai_open"
                                value = -1
                            }
                            set {
                                name = "ai_last_open"
                                value = ""
                            }
                            run {
                                steps = "ai_load"
                            }
                        }
                    }
                }
            }
        }
        column {
            fill_max_size = true
            # The talk and the field stand above the keyboard while it is open.
            ime_padding = true
            background = "surface"
            # The talk follows its newest line only while the reader is at its end, as chats do: scrolling up to read
            # stops it, and sending a message, opening a chat or the jump button starts it again. ai_pinned turns true at
            # the end of the talk, and false only when the last scroll was upward: a talk that grew is not a scroll up.
            effect {
                keys = [floor(scroll_offset("ai")), last_scrolled_backward("ai")]
                if {
                    when = scroll_max("ai") - scroll_offset("ai") < 24
                    set {
                        name = "ai_pinned"
                        value = true
                    }
                    else {
                        if {
                            when = last_scrolled_backward("ai")
                            set {
                                name = "ai_pinned"
                                value = false
                            }
                        }
                    }
                }
            }
            effect {
                keys = [size(ai_items), ai_busy, size(ai_done), ai_running, ai_error, scroll_max("ai")]
                if {
                    when = ai_pinned
                    scroll_to {
                        scroll = "ai"
                        offset = 100000
                    }
                }
            }
            if {
                when = ai_history_open
                # The chats, newest first, in place of the talk: a tap opens one, its menu renames
                # or deletes it, and back returns to the talk that was open.
                divider {}
                if {
                    when = size(ai_chats) == 0
                    box {
                        weight = 1
                        fill_max_width = true
                        padding = 24
                        content_align = "center"
                        text {
                            value = string("page_chat_no_chats")
                            style = "body_medium"
                            color = "on_surface_variant"
                            text_align = "center"
                        }
                    }
                    else {
                        column {
                            weight = 1
                            fill_max_width = true
                            scroll_y = "ai_chats"
                            padding_vertical = 8
                            for {
                                over = ai_chats
                                as = "chat"
                                # The chat that is open is the selected row.
                                row {
                                    fill_max_width = true
                                    align = "center"
                                    background = chat.id == ai_session ? "secondary_container" : "surface"
                                    padding_start = 16
                                    padding_end = 4
                                    column {
                                        weight = 1
                                        padding_vertical = 10
                                        spaced_by = 2
                                        on_click {
                                            set {
                                                name = "ai_session"
                                                value = chat.id
                                            }
                                            set {
                                                name = "ai_error"
                                                value = ""
                                            }
                                            set {
                                                name = "ai_open"
                                                value = -1
                                            }
                                            set {
                                                name = "ai_last_open"
                                                value = chat.id
                                            }
                                            set {
                                                name = "ai_history_open"
                                                value = false
                                            }
                                            run {
                                                steps = "ai_load"
                                            }
                                        }
                                        text {
                                            value = chat.title != "" ? chat.title : chat.first
                                            style = "body_large"
                                            color = "on_surface"
                                            max_lines = 1
                                        }
                                        text {
                                            value = day(chat.updated) == "Today" ? string("page_chat_today") : (day(chat.updated) == "Yesterday" ? string("page_chat_yesterday") : day_month(chat.updated))
                                            style = "body_small"
                                            color = "on_surface_variant"
                                        }
                                    }
                                    box {
                                        icon_button {
                                            icon = "MoreVert"
                                            description = string("page_chat_more_for", chat.title != "" ? chat.title : chat.first)
                                            content_color = "on_surface_variant"
                                            on_click {
                                                set {
                                                    name = "ai_chat_menu"
                                                    value = chat.id
                                                }
                                            }
                                        }
                                        menu {
                                            expanded = ai_chat_menu == chat.id
                                            on_dismiss {
                                                set {
                                                    name = "ai_chat_menu"
                                                    value = ""
                                                }
                                            }
                                            item {
                                                label = string("page_chat_rename")
                                                on_click {
                                                    set {
                                                        name = "ai_chat_menu"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "ai_rename_text"
                                                        value = chat.title != "" ? chat.title : chat.first
                                                    }
                                                    set {
                                                        name = "ai_rename"
                                                        value = chat.id
                                                    }
                                                }
                                            }
                                            item {
                                                label = string("page_chat_delete")
                                                on_click {
                                                    set {
                                                        name = "ai_chat_menu"
                                                        value = ""
                                                    }
                                                    set {
                                                        name = "ai_delete_name"
                                                        value = chat.title != "" ? chat.title : chat.first
                                                    }
                                                    set {
                                                        name = "ai_delete"
                                                        value = chat.id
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
                else {
                    divider {}
                    if {
                        when = size(ai_items) == 0 && !ai_busy && ai_error == ""
                        # Nothing said yet: two lines in the middle of the empty space say what to do and how to
                        # see the commands.
                        box {
                            weight = 1
                            fill_max_width = true
                            padding = 24
                            content_align = "center"
                            column {
                                fill_max_width = true
                                spaced_by = 4
                                text {
                                    fill_max_width = true
                                    value = string("page_chat_empty")
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                    text_align = "center"
                                }
                                text {
                                    fill_max_width = true
                                    value = string("page_chat_empty_help")
                                    style = "body_medium"
                                    color = "on_surface_variant"
                                    text_align = "center"
                                }
                            }
                        }
                        else {
                            box {
                                weight = 1
                                fill_max_width = true
                                content_align = "bottom_center"
                                column {
                                    fill_max_size = true
                                    wrap_content_width = "center"
                                    width_in_max = "expanded"
                                    fill_max_width = true
                                    scroll_y = "ai"
                                    padding_horizontal = 16
                                    padding_vertical = 12
                                    spaced_by = 8
                                    for {
                                        over = range(0, size(ai_items))
                                        as = "at"
                                        if {
                                            when = ai_items[at].kind == "you" || ai_items[at].kind == "command"
                                            # A turn starts with the user's message or command: it sits apart from the turn before.
                                            box {
                                                fill_max_width = true
                                                padding_start = 48
                                                padding_top = at == 0 ? 0 : 16
                                                content_align = "center_end"
                                                text {
                                                    value = ai_items[at].text
                                                    style = "body_medium"
                                                    color = "on_surface_variant"
                                                    shape = "rounded:16"
                                                    background = "surface_container_high"
                                                    padding_horizontal = 12
                                                    padding_vertical = 8
                                                }
                                            }
                                        }
                                        # What a command answered, in the app's own text. Only the /set use text takes
                                        # no value.
                                        if {
                                            when = ai_items[at].kind == "note"
                                            text {
                                                fill_max_width = true
                                                value = ai_items[at].note == "page_chat_set_use" ? string(ai_items[at].note) : string(ai_items[at].note, ai_items[at].value)
                                                style = "body_medium"
                                                color = "on_surface"
                                            }
                                        }
                                        if {
                                            when = ai_items[at].kind == "ai"
                                            markdown {
                                                fill_max_width = true
                                                code_header = true
                                                content = ai_items[at].text
                                                retain_state = true
                                                immediate = true
                                                colors {
                                                    text = "on_surface"
                                                }
                                                typography {
                                                    h1 = "title_large"
                                                    h2 = "title_medium"
                                                    h3 = "title_small"
                                                    h4 = "title_small"
                                                    h5 = "title_small"
                                                    h6 = "title_small"
                                                    text = "body_medium"
                                                    paragraph = "body_medium"
                                                    ordered = "body_medium"
                                                    bullet = "body_medium"
                                                    list = "body_medium"
                                                    quote = "body_medium"
                                                }
                                            }
                                            # Under an answer: its words are copied with one press, and Undo puts the
                                            # files the AI changed back to how they were before the message this answers.
                                            row {
                                                align = "center"
                                                icon_button {
                                                    icon = ai_copied == at ? "Check" : "ContentCopy"
                                                    description = string(ai_copied == at ? "page_chat_copied" : "page_chat_copy")
                                                    content_color = "on_surface_variant"
                                                    on_click {
                                                        call {
                                                            name = "clipboard.copy"
                                                            text = ai_items[at].text
                                                        }
                                                        set {
                                                            name = "ai_copied"
                                                            value = at
                                                        }
                                                        launch {
                                                            name = "chat_ai_copied"
                                                            steps = "ai_copied_done"
                                                        }
                                                    }
                                                }
                                                if {
                                                    when = ai_items[at].undo
                                                    text_button {
                                                        label = string("page_chat_undo")
                                                        enabled = !ai_busy
                                                        on_click {
                                                            set {
                                                                name = "ai_undo_text"
                                                                value = ai_items[at].asked
                                                            }
                                                            set {
                                                                name = "ai_undo"
                                                                value = ai_items[at].message
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if {
                                            when = ai_items[at].kind == "steps"
                                            column {
                                                spaced_by = 4
                                                row {
                                                    height = 48
                                                    align = "center"
                                                    spaced_by = 6
                                                    on_click {
                                                        set {
                                                            name = "ai_open"
                                                            value = ai_open == at ? -1 : at
                                                        }
                                                    }
                                                    icon {
                                                        name = ai_items[at].failed > 0 ? "Close" : "Check"
                                                        size = 14
                                                        tint = "on_surface_variant"
                                                    }
                                                    text {
                                                        value = plural("page_chat_steps", ai_items[at].count)
                                                        style = "label_medium"
                                                        color = "on_surface_variant"
                                                    }
                                                    if {
                                                        when = ai_items[at].failed > 0
                                                        text {
                                                            value = "·"
                                                            style = "label_medium"
                                                            color = "on_surface_variant"
                                                        }
                                                        text {
                                                            value = plural("page_chat_failed", ai_items[at].failed)
                                                            style = "label_medium"
                                                            color = "on_surface_variant"
                                                        }
                                                    }
                                                    icon {
                                                        name = ai_open == at ? "ExpandLess" : "ExpandMore"
                                                        description = string(ai_open == at ? "page_chat_hide_steps" : "page_chat_show_steps")
                                                        size = 16
                                                        tint = "on_surface_variant"
                                                    }
                                                }
                                                if {
                                                    when = ai_open == at
                                                    for {
                                                        over = ai_items[at].steps
                                                        as = "done"
                                                        text {
                                                            value = string(done)
                                                            style = "label_small"
                                                            color = "on_surface_variant"
                                                            padding_start = 20
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    # The request under way: it is drawn from the page until it ends and the talk is read
                                    # from the device again, where it is kept whether it was answered or not.
                                    if {
                                        when = ai_busy
                                        box {
                                            fill_max_width = true
                                            padding_start = 48
                                            padding_top = size(ai_items) == 0 ? 0 : 16
                                            content_align = "center_end"
                                            text {
                                                value = ai_sent
                                                style = "body_medium"
                                                color = "on_surface_variant"
                                                shape = "rounded:16"
                                                background = "surface_container_high"
                                                padding_horizontal = 12
                                                padding_vertical = 8
                                            }
                                        }
                                    }
                                    # The answer as it is being written.
                                    if {
                                        when = ai_busy && ai_streaming
                                        markdown {
                                            fill_max_width = true
                                            code_header = true
                                            chunks = ai_chunks
                                            colors {
                                                text = "on_surface"
                                            }
                                            typography {
                                                h1 = "title_large"
                                                h2 = "title_medium"
                                                h3 = "title_small"
                                                h4 = "title_small"
                                                h5 = "title_small"
                                                h6 = "title_small"
                                                text = "body_medium"
                                                paragraph = "body_medium"
                                                ordered = "body_medium"
                                                bullet = "body_medium"
                                                list = "body_medium"
                                                quote = "body_medium"
                                            }
                                        }
                                    }
                                    # While the AI works: each step it has done, named as it ends, then the step running now by
                                    # its name, or "Working…" while the model decides the next one.
                                    if {
                                        when = ai_busy
                                        column {
                                            spaced_by = 4
                                            for {
                                                over = ai_done
                                                as = "done"
                                                row {
                                                    align = "center"
                                                    spaced_by = 6
                                                    icon {
                                                        name = done == "page_chat_step_failed" ? "Close" : "Check"
                                                        size = 14
                                                        tint = "on_surface_variant"
                                                    }
                                                    text {
                                                        value = string(done)
                                                        style = "label_medium"
                                                        color = "on_surface_variant"
                                                    }
                                                }
                                            }
                                            row {
                                                align = "center"
                                                spaced_by = 6
                                                spinner {
                                                    size = 14
                                                    stroke = 2
                                                }
                                                text {
                                                    value = string(ai_running == "" ? "page_chat_working" : get(ai_step_running, ai_running))
                                                    style = "label_medium"
                                                    color = "on_surface_variant"
                                                }
                                            }
                                        }
                                    }
                                    # A request that failed: one plain sentence, and the same request again right under it.
                                    # With no key kept for the provider the sentence says how to keep one, by the provider's name.
                                    if {
                                        when = ai_error != "" && !ai_busy
                                        column {
                                            text {
                                                value = ai_no_key ? string("page_chat_no_key", ai_model.name) : string("page_chat_error")
                                                style = "body_medium"
                                                color = "error"
                                            }
                                            row {
                                                text_button {
                                                    label = string("page_chat_retry")
                                                    on_click {
                                                        launch {
                                                            name = "chat_ai"
                                                            steps = "ai_send"
                                                        }
                                                    }
                                                }
                                                if {
                                                    when = ai_failed_point
                                                    text_button {
                                                        label = string("page_chat_undo")
                                                        on_click {
                                                            set {
                                                                name = "ai_undo_text"
                                                                value = ai_sent
                                                            }
                                                            set {
                                                                name = "ai_undo"
                                                                value = ai_users + 1
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                # The reader has scrolled up: one press goes back to the newest line.
                                if {
                                    when = !ai_pinned
                                    box {
                                        padding_bottom = 8
                                        surface {
                                            shape = "rounded:24"
                                            color = "surface_container_high"
                                            shadow = 2
                                            icon_button {
                                                icon = "ArrowDownward"
                                                description = string("page_chat_jump")
                                                on_click {
                                                    set {
                                                        name = "ai_pinned"
                                                        value = true
                                                    }
                                                    scroll_to {
                                                        scroll = "ai"
                                                        offset = 100000
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    # The field: one line that grows to six, with send beside it. While the AI works, send is Stop.
                    box {
                        fill_max_width = true
                        content_align = "center"
                    box {
                        wrap_content_width = "center"
                        width_in_max = "expanded"
                        fill_max_width = true
                        padding_horizontal = 16
                        padding_top = 8
                        padding_bottom = 12
                        surface {
                            fill_max_width = true
                            shape = "rounded:28"
                            color = "surface"
                            border = 1
                            border_color = "outline_variant"
                            row {
                                fill_max_width = true
                                align = "bottom"
                                padding_start = 4
                                padding_end = 4
                                text_field {
                                    weight = 1
                                    filled = true
                                    bare = true
                                    value = ai_text
                                    placeholder = string("page_chat_ask")
                                    max_lines = 6
                                    on_change {
                                        set {
                                            name = "ai_text"
                                            value = it
                                        }
                                    }
                                    on_submit {
                                        run {
                                            steps = "ai_ask"
                                        }
                                    }
                                    # Enter sends, as a chat's message box does; with Shift it starts a new line.
                                    on_preview_key_event {
                                        return = type(it) == "KeyDown" && (key(it) == "Enter" || key(it) == "NumPadEnter") && !is_shift_pressed(it)
                                        if {
                                            when = !ai_busy && !blank(ai_text)
                                            run {
                                                steps = "ai_ask"
                                            }
                                        }
                                    }
                                }
                                box {
                                    padding_bottom = 4
                                    if {
                                        when = ai_busy
                                        # Stop: the request is ended where it is, and the talk shown as the device holds it.
                                        icon_button {
                                            icon = "Stop"
                                            description = string("page_chat_stop")
                                            filled = true
                                            on_click {
                                                cancel {
                                                    name = "chat_ai"
                                                }
                                                cancel {
                                                    name = "chat_ai_title"
                                                }
                                                set {
                                                    name = "ai_busy"
                                                    value = false
                                                }
                                                run {
                                                    steps = "ai_load"
                                                }
                                            }
                                        }
                                        else {
                                            icon_button {
                                                icon = "ArrowUpward"
                                                description = string("page_chat_send")
                                                filled = true
                                                enabled = !blank(ai_text)
                                                on_click {
                                                    run {
                                                        steps = "ai_ask"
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
        }
        # A chat is renamed: the name typed is kept in the chat's own table.
        dialog {
            visible = ai_rename != ""
            on_dismiss {
                set {
                    name = "ai_rename"
                    value = ""
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = string("page_chat_rename_title")
                        style = "headline_small"
                    }
                    text_field {
                        fill_max_width = true
                        value = ai_rename_text
                        label = string("page_chat_name")
                        single_line = true
                        on_change {
                            set {
                                name = "ai_rename_text"
                                value = it
                            }
                        }
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = string("page_chat_cancel")
                                on_click {
                                    set {
                                        name = "ai_rename"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                            text_button {
                                label = string("page_chat_save")
                                enabled = !blank(ai_rename_text)
                                on_click {
                                    call {
                                        name = "table.write"
                                        table = "chat.chat_head.${ai_rename}"
                                        as = "chat_head"
                                        row = 1
                                        set = { title = ai_rename_text }
                                    }
                                    if {
                                        when = ai_rename == ai_session
                                        set {
                                            name = "ai_title"
                                            value = ai_rename_text
                                        }
                                    }
                                    set {
                                        name = "ai_rename"
                                        value = ""
                                    }
                                    run {
                                        steps = "ai_history"
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        # Undo is asked first: it removes every change made after that message, by hand or by the AI, and the talk
        # from that message on.
        dialog {
            visible = ai_undo > 0
            on_dismiss {
                set {
                    name = "ai_undo"
                    value = 0
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = string("page_chat_undo_title")
                        style = "headline_small"
                    }
                    text {
                        value = string("page_chat_undo_body", ai_undo_text)
                        style = "body_medium"
                        color = "on_surface_variant"
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = string("page_chat_cancel")
                                on_click {
                                    set {
                                        name = "ai_undo"
                                        value = 0
                                    }
                                }
                            }
                            text_button {
                                label = string("page_chat_undo")
                                on_click {
                                    run {
                                        steps = "ai_restore"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        # A chat is deleted only after it is asked: its table is removed from this device, and it cannot be brought back.
        dialog {
            visible = ai_delete != ""
            on_dismiss {
                set {
                    name = "ai_delete"
                    value = ""
                }
            }
            surface {
                width = 360
                shape = "extra_large"
                tonal = 6
                shadow = 8
                column {
                    fill_max_width = true
                    padding = 24
                    spaced_by = 16
                    text {
                        value = string("page_chat_delete_title")
                        style = "headline_small"
                    }
                    text {
                        value = string("page_chat_delete_body", ai_delete_name)
                        style = "body_medium"
                        color = "on_surface_variant"
                    }
                    box {
                        fill_max_width = true
                        content_align = "center_end"
                        row {
                            spaced_by = 8
                            text_button {
                                label = string("page_chat_cancel")
                                on_click {
                                    set {
                                        name = "ai_delete"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
                                    }
                                }
                            }
                            text_button {
                                label = string("page_chat_delete")
                                on_click {
                                    # The chat's checkpoints go with it, each with the files it keeps: one for each of its
                                    # messages, and one more a request that failed may have left.
                                    call {
                                        name = "koog.chat_history_provider.load"
                                        table = "chat.messages.${ai_delete}"
                                        conversation_id = ai_delete
                                        into = "ai_gone"
                                    }
                                    set {
                                        name = "ai_gone_users"
                                        value = 0
                                    }
                                    for {
                                        over = ai_gone
                                        as = "gone"
                                        if {
                                            when = role(gone) == "User"
                                            set {
                                                name = "ai_gone_users"
                                                value = ai_gone_users + 1
                                            }
                                        }
                                    }
                                    for {
                                        over = range(1, ai_gone_users + 2)
                                        as = "n"
                                        set {
                                            name = "ai_point_head"
                                            value = "chat.checkpoint.${ai_delete}.${n}"
                                        }
                                        call {
                                            name = "file.size"
                                            file = ai_point_head
                                            into = "ai_point_size"
                                        }
                                        if {
                                            when = ai_point_size > 0
                                            call {
                                                name = "file.read"
                                                file = ai_point_head
                                                at = 0
                                                count = ai_point_size
                                                into = "ai_point_bytes"
                                            }
                                            for {
                                                over = range(1, size(split(ai_point_bytes, "\n")))
                                                as = "k"
                                                call {
                                                    name = "file.delete"
                                                    file = "${ai_point_head}.${k}"
                                                }
                                            }
                                            call {
                                                name = "file.delete"
                                                file = ai_point_head
                                            }
                                        }
                                    }
                                    set {
                                        name = "ai_point_bytes"
                                        value = ""
                                    }
                                    set {
                                        name = "ai_gone"
                                        value = []
                                    }
                                    call {
                                        name = "table.delete"
                                        table = "chat.messages.${ai_delete}"
                                    }
                                    call {
                                        name = "table.delete"
                                        table = "chat.chat_head.${ai_delete}"
                                    }
                                    if {
                                        when = ai_delete == ai_session
                                        set {
                                            name = "ai_session"
                                            value = ""
                                        }
                                        set {
                                            name = "ai_last_open"
                                            value = ""
                                        }
                                        run {
                                            steps = "ai_load"
                                        }
                                    }
                                    set {
                                        name = "ai_delete"
                                        value = ""
                                    }
                                    run {
                                        steps = "ai_history"
                                    }
                                    set {
                                        name = "ai_history_open"
                                        value = true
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
"""
