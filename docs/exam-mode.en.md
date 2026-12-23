![cbit](images/exam/cbit.svg)

# cbit exam mode: a guide for teachers

cbit is an editor for programming in C and C++. Its **exam mode** lets you use it to give exams in a
computer lab: while the exam lasts, students can only work on the project the teacher prepared, and
on Windows cbit closes other programs. At the end, each student hands in a `.zip` file with their
code and a log of what happened during the exam.

cbit doesn't cut the internet connection: it closes browser windows, but the computer stays
online. Someone still needs to supervise the room.

This guide explains how to prepare an exam, what students see, and how to grade the deliveries. No
previous knowledge of cbit is needed. It's also available [in Spanish](exam-mode.es.md).

> [!IMPORTANT]
> Exam mode is experimental and is still being tried out in labs. Run a full practice exam on a
> lab computer before using it for a real one.

## Quick guide

1. **Download.** Get cbit from the [cbit website](https://cbit-ide.vercel.app/#download). Any
   version works for preparing the exam: installed or portable.
2. **Prepare.** In cbit, open Preferences (the gear at the top right), go to Exams and click
   Prepare an exam. cbit creates the exam file and shows a five-word passphrase.
3. **Put the folder together and copy it.** Gather the project, the exam file and portable cbit in
   one folder, and copy it to every lab computer.
4. **Give the exam.** Each student opens cbit, clicks Start exam and, at the end, Finish exam.
   Their delivery is a `.zip` file on the desktop.
5. **Grade.** In Preferences → Exams, click Grade deliveries and choose the exam file, the
   students' `.zip` files and the passphrase.

> [!IMPORTANT]
> Write the five-word passphrase down somewhere safe. Without it, the logs in the deliveries can't
> be read, and there's no way to recover it.

## Contents

1. [How it works](#1-how-it-works)
2. [Preparing the exam](#2-preparing-the-exam)
3. [Trying the exam out](#3-trying-the-exam-out)
4. [Copying the exam to the computers](#4-copying-the-exam-to-the-computers)
5. [On the day of the exam](#5-on-the-day-of-the-exam)
6. [Collecting the deliveries](#6-collecting-the-deliveries)
7. [Grading the deliveries](#7-grading-the-deliveries)
8. [Checklist](#8-checklist)
9. [Frequently asked questions](#9-frequently-asked-questions)
10. [Technical appendix](#technical-appendix)

## 1. How it works

Before the actual steps, it helps to know the pieces involved.

### The exam file

A file with the `.cbitexam` extension that cbit creates when you prepare the exam, for example
`First_midterm_Stacks.cbitexam`. It holds the title, the schedule, the name of the project folder
and a few options, such as what to do with other programs. When cbit finds this file, it shows the
exam start screen instead of opening as usual.

Keep a copy of the exam file. When grading, cbit compares the one in each delivery with your copy
to detect whether anyone changed it.

### The exam folder

This is what gets copied to every computer. You put it together by hand, and it holds three
things: the portable version of cbit (which isn't installed), the exam file, and the project the
students start from. The project can include the assignment and reference material as PDF,
Markdown or images, which students open inside cbit.

### The start screen

The first thing students see when they open cbit. It shows the title, the schedule and what will
happen when they start. The **Start exam** button becomes available at the start time, and the
exam begins only when the student clicks it. If the student clicks **Exit** instead, cbit records
it in the log.

### The log

From the moment a student starts until they hand in, cbit records what happens in a file called
`exam.cbitlog`:

- When they started and when they finished.
- Every build, with a copy of the code at that moment.
- The programs it closed (or would have closed).
- Every time cbit was closed and opened again, and which files changed while it was closed.

For example, when grading, a student's log might look like this:

```
19:02  Started the exam
19:05  Closed Google Chrome
19:31  Built with errors          (Show the code)
19:34  Built without errors       (Show the code)
20:10  cbit opened again and the exam continued
20:10  Files changed while cbit was closed: stack.c
20:52  Handed in by Perez, Juan (40123456), code N2JB-9ERB-02AB
```

Here the teacher can see what the code looked like at 19:31 and at 19:34, and what changed in
`stack.c` between the moment cbit closed and 20:10.

Each line of the log is stored **encrypted**: students can't read it, and they can't change it
without it showing. Only someone with the exam passphrase can read it.

### The passphrase

When you prepare the exam, cbit generates a random five-word passphrase, for example
`copper pencil orbit trophy velvet`. It works as the key that opens the logs. cbit doesn't store it
anywhere: if it's lost, the logs of that exam can't be read. You type it only when grading.

For example, the teacher prepares the exam on Monday and writes the passphrase in their notebook.
The exam is on Thursday. On Friday, at home, they open the deliveries in cbit and type the
passphrase. The students never saw it, so none of them could read or edit their log.

### The delivery

When students click **Finish exam**, they type their ID, last name and first name, and cbit
creates a `.zip` file on the desktop named `ID_LastName_FirstName.zip`. It holds the project, the
exam file and the log. For example:

```
40123456_Perez_Juan.zip
├── stack/                          ← the project, as it was when finished
│   ├── stack.cbit
│   ├── main.c
│   └── …
├── First_midterm_Stacks.cbitexam   ← the exam file
└── exam.cbitlog                    ← the encrypted log
```

How that file reaches the teacher (a course website, a USB stick or something else) is up to the
teacher.

### The delivery code

When finishing, cbit also shows a short code like `N2JB-9ERB-02AB`, which sums up everything that
was handed in. If the file changes by a single character, the code changes. It's useful when the
student takes the file away and hands it in later: the teacher writes the code down at the end of
the exam and, when grading, checks that it matches. If deliveries are uploaded to a course website
that records the time and doesn't allow replacing files, the code isn't needed and can be hidden.

For example, the course website is down and students can't upload the `.zip`. Before leaving, each
student shows the teacher the code on their screen, and the teacher writes it next to their name:
Juan Perez, `N2JB-9ERB-02AB`. That night, Juan uploads the file from home. When grading, cbit
works out the code of that file:

- If it's `N2JB-9ERB-02AB`, the file is exactly the one he handed in during the exam.
- If it's different, the file changed after the exam, even if only by one letter.

## 2. Preparing the exam

### Step 1. Set up the project

Start with an empty folder for the exam, for example `Exam/`. The project goes inside it, and cbit
will create the exam file there in step 4.

The exam starts from an ordinary cbit project: a folder with the code files and a `.cbit` file with
its settings. To create one in cbit, use the **New** button (the first one on the toolbar) and
choose **Project**.

You can add the assignment and reference material inside the project folder, for example in a
`material/` subfolder. During the exam, students open them in a cbit tab without leaving the exam.
At the end of this step, the folder looks like this:

```
Exam/
└── stack/                    ← the project
    ├── stack.cbit            ← the project settings
    ├── main.c
    ├── stack.c
    ├── stack.h
    └── material/
        └── assignment.pdf    ← the assignment and reference material
```

The assignment and the code can still be changed after creating the exam, up to one hour before it
starts. From then on, the project only opens as an exam.

### Step 2. Open Prepare an exam

The tools for teachers are in **Preferences**, which opens with the gear icon at the top right (or
with Ctrl+,). In the **Exams** section, click **Prepare an exam…**

![The Prepare an exam window, with every field filled in](images/exam/en/1-preparar.png)

### Step 3. Fill in the details

| Field | What it's for |
|---|---|
| Project folder | The folder from step 1. If a project is open, it's already selected. |
| Title | The name students see, for example "First midterm: Stacks". |
| Day, Starts, Ends | The exam schedule, in the time of the lab computers. |
| ID field | What identifies the student, for example "Student ID" or "Enrollment number". |
| How to hand in | The instruction students see when finishing, for example "Upload the .zip file to the course page." |
| Show the delivery code when finishing | Whether students see the delivery code. See [The delivery code](#the-delivery-code). |
| Other programs | "Close them" for the real exam. "Only record them (to try it out)" closes nothing and only records what it would have closed. See [Appendix A](#appendix-a-other-programs). |

### Step 4. Create the exam and write down the passphrase

When you click **Create exam**, cbit saves the exam file in the folder that holds the project and
shows the passphrase. The file name comes from the exam title:

```
Exam/
├── First_midterm_Stacks.cbitexam   ← new: the exam file
└── stack/
    └── …
```

![The Exam ready window, with the location of the file and the passphrase](images/exam/en/2-frase.png)

> [!IMPORTANT]
> Write the passphrase down before closing this window. The **Copy** button copies it to the
> clipboard. When typing it later, capital letters and accents don't matter.

### Step 5. Keep a copy of the exam file

**Show in folder** opens the folder where the `.cbitexam` file was saved. Keep a copy somewhere
students can't reach, for example on the teacher's computer.

## 3. Trying the exam out

Before the day of the exam, try it on a lab computer, the way a student would. The real exam
won't do for this: its **Start exam** button only becomes available at the start time. So you
prepare a separate **practice exam**, scheduled for the time of the test:

1. Create a `Practice/` folder, separate from `Exam/`, and copy the project folder into it. It has
   to be separate because cbit won't open a folder with two exam files.
2. With **Prepare an exam**, create an exam on that copy, titled "Practice", scheduled for now and
   with "Only record them" in Other programs. It gets its own passphrase, different from the real
   exam's.
3. Add portable cbit to `Practice/` (see [section 4](#4-copying-the-exam-to-the-computers)) and
   copy `Practice/` to a lab computer.
   The teacher's computer ends up with both folders side by side:

   ```
   Documents/
   ├── Exam/                         ← the real exam
   │   ├── First_midterm_Stacks.cbitexam
   │   └── stack/
   └── Practice/                     ← the practice exam
       ├── cbit/
       ├── Practice.cbitexam
       └── stack/                    ← copy of the project
   ```

4. On that computer, open cbit, click **Start exam**, open some program, build, and click
   **Finish exam**.
5. Grade that delivery (see [Grading the deliveries](#7-grading-the-deliveries)) with the practice
   passphrase, to see how it works and which programs would have been closed.

With "Only record them" nothing is closed, and grading shows which programs would have been. If
one the lab needs shows up, better to find out before the exam.

> [!IMPORTANT]
> "Only record them" is for trying it out. The real exam must have "Close them" in Other programs.

## 4. Copying the exam to the computers

You put the exam folder together by hand. After step 4 of the preparation it already holds the
project and the exam file. What's left is adding portable cbit, so that it looks like this:

```
Exam/
├── cbit/                           ← new: portable cbit
│   ├── cbit.exe
│   └── toolchain/                  ← the compiler and the debugger
├── First_midterm_Stacks.cbitexam   ← the exam file
└── stack/                          ← the project
    ├── stack.cbit
    ├── main.c
    ├── stack.c
    ├── stack.h
    └── material/
        └── assignment.pdf
```

For the `cbit/` folder, choose the Windows 64-bit **portable .zip** in the downloads section of
the [cbit website](https://cbit-ide.vercel.app/#download) (the 32-bit one is only for 32-bit
computers). Unzip it inside `Exam/` and name the resulting folder `cbit`. The portable version
includes the compiler and needs no installation or administrator rights.

Copy that whole folder to every computer, for example to the desktop or to a documents folder. To
open the exam, students open `cbit\cbit.exe`: cbit finds the exam file in the folder above.

### Several sessions

Each exam file has a single schedule. If the same exam is given in two sessions, each session needs
its own exam: prepare one per session, each with its own folder, schedule and passphrase. For
example, for a morning and an evening session titled "Stacks morning" and "Stacks evening":

```
Documents/
├── Exam morning/
│   ├── cbit/
│   ├── Stacks_morning.cbitexam   ← 9:00 to 11:00, with its passphrase
│   └── stack/
└── Exam evening/
    ├── cbit/
    ├── Stacks_evening.cbitexam   ← 19:00 to 21:00, with another passphrase
    └── stack/
```

When grading, each session's deliveries are opened with that session's exam file.

If the same computer is used in several sessions, copy each session's folder before it starts,
instead of reusing the previous session's. If a student opens an exam that was already finished on
that computer, cbit warns about it but doesn't prevent it.

> [!NOTE]
> The exam file can also go inside the project folder. If cbit is installed on the computer, the
> exam also opens by double-clicking the `.cbitexam` file.

## 5. On the day of the exam

### The start screen

Students open cbit and see the start screen. Before the start time, the **Start exam** button is
waiting.

> [!WARNING]
> When the exam starts, cbit also closes the programs that **were already open**. If one doesn't
> close within 5 seconds, for example because it asks whether to save changes, cbit forces it to
> close and anything unsaved is lost. Ask students to save and close everything before starting.

![The exam start screen, with the schedule and what happens when starting](images/exam/en/3-inicio.png)

### During the exam

When the exam starts, cbit empties the clipboard and opens the project. Students work as in any cbit
project: they edit, build, run their program at the bottom of the window and can use the debugger.
The time left and the **Finish exam** button appear at the top right.

cbit doesn't save while students type, but it saves every file each time they build and when the
exam is finished. If the power goes out, whatever was written since the last save or build is lost.

![cbit during the exam, with the clock and the Finish exam button at the top right](images/exam/en/4-examen.png)

| If the student… | cbit… |
|---|---|
| opens another program | on Windows, closes it, beeps and records it in the log. |
| tries to open a file outside the project | doesn't allow it: during the exam, Open, recent projects and links are gone. |
| closes cbit or the computer restarts | offers **Continue exam** when opened again, and records which files changed while it was closed. |
| keeps working after the end time | lets them. Grading shows how many minutes late they handed in. |

The clock turns yellow when 15 minutes are left and red when 5 are left. Students can hide it with
the eye icon.

### Students who arrive late

A student who arrives late, but before the end time, starts as usual. The clock counts down to the
same end time as everyone else, so they lose the time they were late. If the teacher wants to make
up for it, they can let the student keep going after the end time: cbit doesn't stop them, and
grading shows how many minutes late they handed in.

If they arrive after the end time, for example to take the exam at another time with permission,
the start screen offers **Start outside the schedule**. They get the same length of time as
everyone else, counted from when they start, and grading shows "Started outside the schedule".

### Finishing the exam

When students click **Finish exam**, they fill in their ID, last name and first name. They can leave
a note for the teacher, for example "I started late, as agreed", which shows up when grading. The
window lists the files that will be handed in and the result of the last build.

![The Finish exam window, with the student's details](images/exam/en/5-terminar.png)

To avoid handing in by mistake, the **Finish and hand in** button must be held down. After handing
in, the project can no longer be edited. cbit shows where the `.zip` file is, the "How to hand in"
instruction and, if it was chosen, the delivery code.

## 6. Collecting the deliveries

Each student ends up with an `ID_LastName_FirstName.zip` file on the desktop of their computer. The
teacher decides how to collect them, and the "How to hand in" text reminds students of it.

> [!TIP]
> The safest option is one that records the time and doesn't allow replacing the file, such as an
> assignment on a course website. If a student takes the file away to hand it in later, write down
> their delivery code before they leave.

> [!IMPORTANT]
> If students defend their exam on the same computer after handing in, type the passphrase on that
> computer only once **everyone** has handed in. With the passphrase, a student who hasn't handed
> in yet could edit their log without it showing. Until then, grade on the teacher's computer.

## 7. Grading the deliveries

### Opening the deliveries

1. In **Preferences → Exams**, click **Grade deliveries…**
2. In "Original exam file", choose the copy of the `.cbitexam` file you kept.
3. In "Deliveries", choose the students' `.zip` files, or the folder that holds them all.
4. Type the exam passphrase.
5. Choose an empty folder where cbit will unpack the deliveries.

cbit unpacks each delivery into its own subfolder and switches to **grading mode**. For example, if
the `Grading/` folder was chosen:

```
Grading/
├── First_midterm_Stacks.cbitgrade   ← grades, comments and reports
├── 38987654_Gomez_Ana/              ← Ana Gomez's delivery
│   ├── stack/
│   ├── First_midterm_Stacks.cbitexam
│   └── exam.cbitlog
└── 40123456_Perez_Juan/
    └── …
```

The original `.zip` files aren't modified.

### The grading panel

The list of students appears on the right. Choosing one opens their project in cbit: it can be
read, built and run like any other.

![Grading mode, with the student's project on the left and their report on the right](images/exam/en/6-correccion.png)

The screenshot is from a practice exam with "Only record them", which is why it says some programs
"would have closed (simulation)". In a real exam it says how many were closed.

For each student, the panel shows:

- Three checks marked ✓ or ✘: **Exam file** (it matches the teacher's copy), **Log** (no line is
  missing or altered) and **Files** (the code is the same as when the student finished).
- The delivery code, when the student started and finished, how many programs were closed and how
  many times they built.
- In red, the warnings worth looking at, for example files changed while cbit was closed or a
  delivery well after the end time (the full list is in [Appendix C](#appendix-c-what-grading-checks)).
- **View the log**, which shows everything recorded during the exam, with the code of every build.
- The **Grade** and **Comment** fields and the **Graded** checkbox, for the teacher.

Students with something to look at are marked with ✘ in the list.

### What to do about a ✘ or a warning

A ✘ or a warning doesn't prove cheating by itself. Some have common explanations:

| Warning | Possible innocent explanation | What to check |
|---|---|---|
| ✘ on Exam file | The exam file of another exam or session was chosen when grading. | That the copy chosen is the one for that exam and session. |
| ✘ on Log | Rarely has an innocent explanation. | **View the log**: which lines are missing or altered. |
| ✘ on Files | Rarely has an innocent explanation: the code changed after finishing. | Download the delivery from the course website again. If the delivery code was written down, compare it. |
| Files changed while cbit was closed | A sync program, such as OneDrive, touched the files. | **See the changes**: if code was added, who wrote it. |
| Exam already finished on that computer | An earlier session used the same folder without copying it again. | The dimmed lines of the log belong to that earlier student. |
| Started outside the schedule | An authorized late arrival. | The note the student left when finishing. |
| Minutes after the end time | Extra time given in the room. | Whether the teacher gave it. |
| `.zip` unpacked and packed again | The student opened it to check it and zipped it again. | That Files has a ✓. |
| File name doesn't match the details | The course website added a prefix when downloading, or the student fixed a typo in their name. | The details the student typed when finishing. |
| More than one cbit used | The installed cbit was opened once instead of the portable one. | The cbit locations in the log. |

### Saving and continuing another day

Everything typed in the panel is saved automatically, in a `.cbitgrade` file inside the chosen
folder. To continue another day: **Preferences → Exams → Continue grading…**, without typing the
passphrase again. **Export to CSV** makes a spreadsheet with each student's ID, name, grade and
comment, which any spreadsheet program can open.

> [!TIP]
> Building and running a student's project means running their program on the teacher's computer.
> With a suspicious delivery, read the code before running it.

## 8. Checklist

Before the day of the exam, check each item:

- [ ] The project is ready, with the assignment and the material inside its folder.
- [ ] The exam is created and the passphrase is written down somewhere safe.
- [ ] There's a copy of the `.cbitexam` file outside the lab computers.
- [ ] A full practice exam was run on a lab computer, and that delivery was graded.
- [ ] The real exam has "Close them" in Other programs.
- [ ] The date and time of the lab computers are correct.
- [ ] The exam folder is copied to every computer.
- [ ] Students know how to hand in the `.zip` file.
- [ ] When starting, students save and close any programs they have open.

## 9. Frequently asked questions

### Does cbit need to be installed, or administrator rights?

No. The portable version works from any folder, including a USB stick, and includes the compiler
and the debugger.

### Does it work on Linux and macOS?

Yes, but closing other programs is only available on Windows. On Linux and macOS, cbit keeps
students inside the exam project and keeps the log all the same.

### Does cbit block the internet?

No. It closes the windows of browsers and of other programs that are opened, but it doesn't cut
the computer's connection.

### What if the power goes out or the computer restarts?

When cbit opens again, the start screen offers **Continue exam**, and whatever was saved is still
in the project. The log records the interruption and the files that changed while cbit was closed.

### Does cbit end the exam at the end time?

No. The clock reaches zero, but students can keep working. Grading shows how many minutes after the
end time each one handed in, so extra time can be given and you can tell who used it.

### What if the passphrase is lost?

The logs of that exam can't be read, and there's no way to recover it. The students' code is still
available inside each `.zip` file.

### Can the texts students see be changed?

Yes. The ID field and the instruction on how to hand in are chosen when preparing the exam. So is
the title.

### Does it get along with antivirus software?

cbit doesn't install anything or use techniques that antivirus programs usually block, and it never
closes the windows of the most common antivirus programs (the list is in
[Appendix A](#appendix-a-other-programs)). In the test run in a university lab, the antivirus
showed no warnings.

### Can students still cheat?

Exam mode makes cheating harder and leaves a record of much of it, but it can't prevent all of it.
For example, it doesn't stop the student's program from reading files in other folders of the
computer. Someone still needs to supervise the room. [Appendix D](#appendix-d-scope-and-limits)
details what it protects and what it doesn't.

## Technical appendix

This part is for anyone who wants the details of each option and how cbit works inside. It isn't
needed to give an exam.

### Appendix A. Other programs

The "Other programs" option only has an effect on Windows.

| Value | Behavior |
|---|---|
| Close them (`close`) | Closes the windows of other programs as if the student clicked the ✕. If the program still has open windows after 5 seconds, it's forced to close. Beeps and records it in the log. |
| Only record them (`simulate`) | Closes nothing and records what it would have closed. |
| Do nothing (`off`) | Neither closes nor records. Can only be chosen by editing the exam file. |

cbit closes **windows**. Programs without windows, such as services or the antivirus engine, are
left alone. These are never closed:

- Windows components: the desktop, the taskbar, the Start menu, search and system notifications.
- Accessibility tools: Narrator, Magnifier and the on-screen keyboard.
- The warnings and panels of antivirus programs installed in Program Files: Windows Defender,
  HP Wolf Security (Sure Click), Avast, AVG, Bitdefender, ESET, Kaspersky, Malwarebytes, McAfee,
  Norton, Symantec, Sophos, Trend Micro, Panda, CrowdStrike and SentinelOne.
- The programs cbit starts: the compiler, the debugger and the student's program.

A program run as administrator can't be closed from cbit. In that case it's recorded as "Couldn't
close" and shows up when grading.

### Appendix B. The .cbitexam file

A text file in TOML format. It can be opened with any text editor, and also written by hand from
the template [`exam-template.cbitexam`](exam-template.cbitexam).

| Field | Contents |
|---|---|
| `title` | Exam title. |
| `subtitle` | Optional text below the title, for example the course name. |
| `start`, `end` | Start and end, in local time: `"2027-04-20 19:00"`. |
| `project` | Name of the project folder, next to the file. |
| `id_label` | Name of the ID field. Empty uses the default text. |
| `delivery_note` | Instruction for handing in. |
| `show_code` | `true` or `false`: whether the delivery code is shown. |
| `watchdog` | `"close"`, `"simulate"` or `"off"` ([Appendix A](#appendix-a-other-programs)). |
| `public_key` | Public key the log is encrypted with. |

cbit always generates the public key from the passphrase, so you can't choose your own passphrase.
cbit looks for the exam file in its own folder, in the folder above and in that folder's
subfolders, and must find exactly one. The path can also be passed as an argument:
`cbit.exe "First_midterm_Stacks.cbitexam"`.

From one hour before the start until the end, and while an exam is started but not handed in, the
project only opens as an exam, with any cbit, even an installed one. The log records which cbit was
used (version and location). Days before, the teacher can open the project normally to prepare it.

The log is kept in the hidden `.cbit-exam` folder, inside the project. The state of the exam
(started, finished) is kept in the user's cbit data folder, with a copy in `.cbit-exam`.

### Appendix C. What grading checks

Besides the three checks, the report can show these warnings:

- Files changed while cbit was closed. **See the changes** shows the lines added and removed.
- A start outside the schedule.
- An exam that had already been finished on that computer: the student started again and handed
  in again.
- The minutes after the end time.
- A `.zip` file that was unpacked and packed again.
- A file name that doesn't match the details typed when finishing.
- More than one cbit used in the same exam.

The lines of an earlier student on the same computer are dimmed. A delivery added by mistake can
be **excluded**: it's crossed out, isn't counted or exported, and its files stay on disk.

### Appendix D. Scope and limits

cbit runs on the student's computer and its code is open, so nothing it stores on that computer
can be considered secret. Within that limit, exam mode can:

- Keep students inside the project and close the programs they open.
- Leave a record of what happened during the exam.
- Check that the delivery wasn't changed **after** the exam was finished.

On its own it doesn't prove that nothing was changed **during** the exam. The references that
can't be forged are outside the student's computer: the copy of the exam file the teacher keeps,
the schedule, the time the delivery reached the course website, and supervision in the room.

Known limits:

- Closing other programs only works on Windows.
- Someone with programming skills, the public key and enough time can forge a whole fake log
  before handing in. Deleting or editing single lines, on the other hand, shows.
- Without administrator rights, it isn't possible to prevent or record the student's program
  reading files outside the folder (for example, with `fopen`). The copies of the code saved at
  every build stay in the log even if the student deletes that code later.

### Appendix E. How the log is protected

- **The passphrase and the keys.** The passphrase is chosen at random from a list of 2048 words
  (the BIP-39 lists, in the language of the interface). Argon2id turns it into an X25519 key pair.
  Only the public key goes into the exam file. The private key isn't stored: it's worked out again
  from the passphrase when grading.
- **The lines of the log.** Each line is encrypted as a "sealed box" (`crypto_box`) for the public
  key, with a throwaway key per line. Not even the student's own cbit can read what it already
  wrote.
- **The chain.** Each line includes the fingerprint (SHA-256) of the previous one, so removing,
  changing or reordering a line breaks the chain and shows when grading.
- **The delivery code.** It's 60 bits of the SHA-256 fingerprint of everything handed in, written
  as 12 characters.
