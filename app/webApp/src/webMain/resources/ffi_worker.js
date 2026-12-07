// The metadata calls on web. A browser has no paths, and it gives a file that is read and written at a place
// without waiting (a sync access handle) only to a worker: this is that worker, one for the app, started at its first
// metadata call. A call names the FFI's function, the files it takes in the function's own order, and its texts. A
// file is taken as "read" (the file as it is) or "replace" (a new file `<name>.new` the function writes, which takes
// the file's place in one step when the function is done and is removed when it fails, as ExifTool writes a file).
// The worker opens the files, hands them to the function, closes them and answers on the call's own port.
import start, * as ffi from "./ffi.js";

const started = start();

onmessage = async (event) => {
    const call = event.data;
    const open = [];
    let answer;
    try {
        await started;
        for (const [name, how] of call.files) {
            const kept = how === "replace" ? name + ".new" : name;
            try {
                const folder = await kept.split("/").slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory());
                open.push(await (await folder.getFileHandle(kept.split("/").pop(), { create: how === "replace" })).createSyncAccessHandle());
            } catch (error) {
                throw error && error.name === "NotFoundError" ? new Error("this device keeps no file " + name) : error;
            }
            if (how === "replace") open[open.length - 1].truncate(0);
        }
        answer = { answer: ffi[call.name](...open, ...call.texts) };
    } catch (error) {
        answer = { error: String(error && error.message ? error.message : error) };
    }
    for (const handle of open) handle.close();
    for (const [name, how] of call.files) {
        if (how !== "replace") continue;
        try {
            const folder = await name.split("/").slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory());
            if (answer.error === undefined) await (await folder.getFileHandle(name.split("/").pop() + ".new")).move(folder, name.split("/").pop());
            else await folder.removeEntry(name.split("/").pop() + ".new");
        } catch (error) {
            if (answer.error === undefined) answer = { error: String(error && error.message ? error.message : error) };
        }
    }
    event.ports[0].postMessage(answer);
};
