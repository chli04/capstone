<h1 align="center">Capstone - Multi-Step Windows Automation Runner on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6f42c1?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Capstone - workflow automation, config file runner, task sequencing, Windows scripting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Capstone on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Installer</h2>

<p align="center">
  <a href="https://chli04.github.io/capstone/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Capstone

Capstone is a Windows desktop tool from the Capstone project for building and running multi-step automation workflows from a single configuration file. It chains actions such as file operations, command execution, and application launches into repeatable sequences you can trigger and monitor from one window.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 1809 or later) | Windows 11 (23H2 or later) |
| CPU | Dual-core 1.8 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Not required for local workflows | Broadband for remote steps and updates |
| Storage | 200 MB free | 1 GB free for workflow logs and backups |
| Workflow engine | .NET 6 Desktop Runtime | .NET 8 Desktop Runtime |

## Recipes

### Recipe 1: Build your first workflow from a config file

Create a runnable multi-step workflow by authoring a single config file.

1. Open Capstone and click **File > New Workflow**.
2. In the editor pane, add steps using the step palette on the right, or paste an existing YAML definition.
3. Click **Validate** to check step order and parameter syntax.
4. Click **Save As** and choose `daily-sync.capstone` in your workflows folder.

**Gotcha:** Validation only checks structure, not whether referenced paths exist, so a workflow can validate yet fail on step one at runtime.

### Recipe 2: Chain a file copy into a command step

Sequence a copy action followed by a shell command that processes the copied files.

1. Add a **File Copy** step and set source and destination folders in the Properties panel.
2. Add a **Run Command** step directly below it and enter your executable and arguments.
3. Drag the command step to confirm it sits after the copy in the step list.
4. Click **Run** and watch each step turn green in the run log.

**Gotcha:** File Copy returns immediately on large folders unless **Wait for completion** is checked in its properties, so the command may run before files land.

### Recipe 3: Schedule a workflow with Windows Task Scheduler

Run a saved workflow automatically on a daily schedule.

1. Open **File > Export > Task Scheduler XML** for the workflow you want to schedule.
2. Import the exported XML through **Task Scheduler > Import Task**.
3. Set the trigger time and confirm the Action points to `Capstone.exe` with the `--run` flag and your workflow file.
4. Save the task and use **Run** in Task Scheduler to test it once.

**Gotcha:** Scheduled runs use the task's account context, so map drive letters with full UNC paths instead of relying on user-mapped drives.

### Recipe 4: Pass parameters into a workflow at run time

Reuse one workflow with different folders or values instead of duplicating it.

1. Open your workflow and click **Variables** in the left sidebar.
2. Add a variable such as `targetFolder` and mark it as **Required**.
3. Reference it in steps as `{{targetFolder}}` in path or argument fields.
4. Run from the command line with `Capstone.exe --run sync.capstone --set targetFolder="D:\Archive"`.

**Gotcha:** Variable names are case-sensitive in references but not in the Variables panel, so mismatched casing shows as an unresolved placeholder.

### Recipe 5: Add a failure branch to stop runaway steps

Prevent later steps from running when an earlier one fails.

1. Select the step that must succeed and open its **On Failure** tab.
2. Choose **Stop workflow** and optionally check **Send notification**.
3. Repeat for any other critical steps in the sequence.
4. Run the workflow with a deliberately bad path and confirm execution halts at the failing step.

**Gotcha:** Steps with **On Failure** set to **Continue** still report success to the run log, so review the summary count, not just the final status.

### Recipe 6: Review and re-run from the execution log

Diagnose a failed run and retry only the steps that need it.

1. Open the **Run History** tab and double-click the failed run.
2. Expand the red step to read its exit code and error output.
3. Fix the underlying cause, such as a missing file or wrong argument.
4. Click **Re-run from failed step** to resume without repeating successful steps.

**Gotcha:** Re-run from failed step reuses the original run's variable values, so changed variables require a full new run instead.
​
## FAQ

### Can Capstone run workflows without a logged-in desktop session?
Scheduled tasks run under the task's configured account, so choose **Run whether user is logged on or not** and verify any steps needing a desktop session, such as GUI app launches, still behave.

### What config file formats does Capstone accept?
Capstone reads its own `.capstone` YAML-based format and can import plain YAML or JSON definitions that follow the documented step schema. Other formats must be converted first.

### How do I keep secrets out of a workflow file?
Store credentials as environment variables or in the **Variables** panel marked as **Secret**, then reference them by name. Secret values are masked in the run log and excluded from exports.

### Can I run two workflows at the same time?
Yes, from separate Capstone windows or separate scheduled tasks. Avoid pointing concurrent workflows at the same destination folder unless your steps include their own locking.

## Notes

Capstone is an independent project; Windows, Task Scheduler, and .NET are trademarks of Microsoft Corporation. Workflow behavior depends on your Capstone version, so check the release notes bundled with each build before relying on step options described here.

<!-- m:6046227c29 -->
