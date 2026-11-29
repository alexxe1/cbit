// Source language: defines which strings exist. Other languages must match this shape.
// Strings only (so translations can live in plain .json files); use {placeholders} + format().
export const en = {
  toolbar: {
    newFile: "New",
    open: "Open",
    save: "Save",
    saveAs: "Save as",
    saveAll: "Save all",
    undo: "Undo",
    redo: "Redo",
    build: "Build",
    run: "Run",
    buildAndRun: "Build and run",
    rebuildAll: "Rebuild all",
    stop: "Stop",
    zoomOut: "Zoom out",
    zoomIn: "Zoom in",
  },
  editor: {
    close: "Close",
    unsaved: "Unsaved changes",
    emptyTitle: "No open files",
    newFile: "New file",
    openFile: "Open file",
  },
  dialogs: {
    cFiles: "C/C++ files",
    allFiles: "All files",
    save: "Save",
    saveAll: "Save all",
    dontSave: "Don't save",
    cancel: "Cancel",
    quitWithoutSaving: "Close without saving",
    saveChanges: "Do you want to save the changes to {name}?",
    unsavedOnQuit: "Some files have unsaved changes. Do you want to save them before closing?",
    openError: "Couldn't open {name}.",
    saveError: "Couldn't save {name}.",
  },
  panel: {
    problems: "Problems",
    output: "Output",
    buildLog: "Build log",
    noProblems: "No problems.",
    noOutput: "Nothing has run yet.",
    noBuildLog: "Nothing has been built yet.",
  },
  status: {
    notBuilt: "Not built yet",
    position: "Ln {line}, Col {column}",
    changeTheme: "Change theme",
    changeLanguage: "Change language",
  },
};

export type Translation = typeof en;
