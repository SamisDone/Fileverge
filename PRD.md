# FILEVERGE

## Product Requirements Document

**Product name:** Fileverge  
**Tagline:** Know what matches. Find what doesn't.  
**Category:** Desktop file and folder comparison utility  
**Product type:** Local-first desktop application  
**Initial platforms:** Windows and Linux  
**Proposed stack:** Tauri 2, React, TypeScript, Tailwind CSS, Rust  
**Database:** SQLite  
**Status:** Product specification — ready for implementation planning  
**Version:** 1.0

---

# 1. Product Overview

## 1.1 What is Fileverge?

Fileverge is a desktop application that helps users compare two files or folders, verify copied data, identify differences, and understand exactly what changed.

Users select two files or two directories. Fileverge examines their contents, compares relative paths, verifies file content, and presents the results in a clear, structured interface.

It answers questions such as:

- Did all my files copy correctly to another drive?
- Is this backup identical to the original?
- What changed between these two project folders?
- Which files are missing?
- Are these two files actually identical?
- Why is Fileverge reporting a difference?
- Which files could not be verified?

The application should make these tasks straightforward without requiring users to understand technical comparison terminology.

## 1.2 Core Product Promise

**Know what matches. Find what doesn't.**

Fileverge makes file and folder comparison understandable, reliable, and accessible.

## 1.3 Product Philosophy

Fileverge follows these principles:

1. **Local-first:** Comparisons happen on the user's computer.
2. **Privacy:** No account, cloud processing, or file uploads are required.
3. **Read-only:** The application never modifies the files being compared.
4. **Trustworthy:** Every result must accurately explain what was checked.
5. **Focused:** Fileverge is a comparison and verification utility, not a general-purpose file manager.
6. **Desktop-oriented:** The application should feel purpose-built for Windows and Linux.
7. **Simple:** Advanced functionality should not make ordinary workflows complicated.
8. **Independent:** The product should have its own identity, architecture, and visual language.

## 1.4 Relationship with Parked

Fileverge is a separate product from Parked.

Parked helps users resume unfinished work by preserving their working context, progress, and next actions.

Fileverge helps users compare and verify filesystem contents.

| Parked                 | Fileverge              |
| ---------------------- | ---------------------- |
| Work resumption        | File verification      |
| Task checkpoints       | Comparison results     |
| Working context        | Filesystem differences |
| Next actions           | Verification outcomes  |
| Workspace organization | Content inspection     |

The products may share a broader philosophy:

- Local-first software.
- No unnecessary accounts.
- Focused functionality.
- Native desktop interaction.
- Minimal friction.
- Thoughtful visual design.
- No unnecessary AI features.

Do not copy Parked's interface or architecture blindly. Each product must have a design appropriate to its purpose.

---

# 2. Problem Statement

Comparing files and folders is a common computer task.

People regularly copy files between computers, move data to external drives, maintain backups, compare project versions, and investigate unexpected changes.

However, existing comparison utilities often expose extensive functionality that ordinary users do not need.

A backup user may only want to know whether a copy is complete.

A developer may want to identify changed project files without navigating an unnecessarily complicated workflow.

An everyday user may simply want to know whether two folders contain the same data.

The underlying problem:

**Users need a reliable and understandable way to determine whether two locations contain the same files and content.**

Fileverge addresses this through a verification-first comparison experience.

---

# 3. Target Audience

Fileverge serves three audiences through one comparison engine.

## 3.1 Everyday Computer Users

Typical use cases:

- Comparing two folders.
- Checking copied files.
- Finding missing files.
- Comparing documents.
- Checking external-drive copies.
- Investigating differences between two directories.

Primary need:

A simple explanation of whether two locations match.

## 3.2 Developers

Typical use cases:

- Comparing two project directories.
- Identifying changed source files.
- Comparing configuration files.
- Excluding generated directories.
- Inspecting line-by-line differences.
- Comparing local project copies.

Primary need:

Fast, understandable project comparison.

## 3.3 Backup and File-Management Users

Typical use cases:

- Verifying backups.
- Checking external-drive transfers.
- Comparing archived copies.
- Identifying incomplete copies.
- Detecting modified files.
- Producing verification reports.

Primary need:

Reliable content verification and an auditable explanation of results.

## 3.4 Initial Launch Audience

Design for all three audiences, but prioritize people verifying copied folders and backups during initial product positioning.

This provides a clear problem and a measurable product outcome.

Developer functionality should be included where it fits naturally without overwhelming the primary experience.

---

# 4. Product Positioning and Competition

## 4.1 Existing Alternatives

Fileverge enters an established category.

### WinMerge

Website: https://winmerge.org/

- Open-source comparison utility.
- File and folder comparison.
- Text and binary comparison.
- Advanced filtering.
- Three-way comparison.

### Beyond Compare

Website: https://www.scootersoftware.com/

- Commercial comparison utility.
- Advanced file and folder comparison.
- Detailed filtering.
- HTML reports.
- Synchronization and merging functionality.

### Meld

Website: https://meld.app/

- Open-source comparison utility.
- File and directory comparison.
- Two-way and three-way comparison.
- Version-control integration.

### FreeFileSync

Website: https://freefilesync.org/

- Folder comparison.
- Synchronization previews.
- Backup-oriented workflows.
- External-drive support.

These competitors already implement many features in Fileverge's proposed MVP.

Fileverge must not claim that basic folder comparison, SHA-256 hashing, or report generation are unique capabilities.

## 4.2 Competitive Differentiation

Fileverge should compete through five product characteristics.

### A. Verification-first experience

The user should immediately understand whether their files match.

Present:

- Verified identical files.
- Modified files.
- Missing files.
- Additional files.
- Files that could not be verified.

### B. Explainable differences

Do not simply display "Different".

Explain why:

- Different content.
- Different file size.
- Same content but different modification timestamp.
- Missing on one side.
- Inaccessible file.
- File changed during scanning.

### C. Comparison presets

Provide workflows appropriate for different user intentions.

### D. Read-only operation

The application should never silently synchronize, overwrite, delete, or modify compared files.

### E. Purpose-built desktop UX

Prioritize a fast and understandable comparison workflow rather than exposing every advanced feature immediately.

These are intended advantages. Their actual superiority must be validated through usability testing against existing tools.

---

# 5. Product Scope

## 5.1 MVP Scope

The initial release must include:

- Individual file comparison.
- Recursive folder comparison.
- Content verification.
- SHA-256 hashing.
- Missing and additional file detection.
- Modified-file detection.
- Identical-file detection.
- Unable-to-compare classification.
- Metadata comparison.
- Text-file diff viewer.
- Binary-file comparison summary.
- Search and filtering.
- Progress reporting.
- Cancellation.
- Comparison presets.
- CSV export.
- HTML export.
- Comparison history.
- Dark and light themes.
- Windows and Linux packaging.

## 5.2 Explicitly Out of Scope

Do not implement these in the MVP:

- File synchronization.
- Automatic backup creation.
- File deletion.
- File cleanup.
- File merging.
- File editing.
- Cloud storage integration.
- User accounts.
- Team collaboration.
- AI-generated explanations.
- Automatic conflict resolution.
- Three-way comparison.
- Mobile applications.
- Duplicate-file cleanup.
- Continuous background monitoring.
- Automatic synchronization schedules.

Fileverge is an inspection and verification utility.

It is not a synchronization or backup-management product.

---

# 6. Core User Workflows

## 6.1 Compare Two Folders

1. User opens Fileverge.
2. User selects New Comparison.
3. User selects the left folder.
4. User selects the right folder.
5. Fileverge validates both selections.
6. User selects a preset or uses the default.
7. User starts comparison.
8. Fileverge scans both directories.
9. Fileverge compares relative paths.
10. Fileverge verifies file content.
11. Results appear in the comparison workspace.
12. User filters or inspects results.
13. User optionally exports a report.

Expected outcome:

The user understands which files match and which do not.

## 6.2 Compare Two Files

1. User selects two individual files.
2. Fileverge validates the selections.
3. Fileverge compares file sizes and contents.
4. If both are supported text files, Fileverge offers a side-by-side diff.
5. If they are binary files, Fileverge displays a concise comparison summary.
6. User can export the result.

Expected outcome:

The user knows whether the files are identical and can inspect supported differences.

## 6.3 Verify a Backup

1. User selects the original folder.
2. User selects the backup folder.
3. User chooses Backup Verification.
4. Fileverge recursively scans both folders.
5. Fileverge verifies content using SHA-256.
6. Fileverge identifies missing, additional, and modified files.
7. Fileverge identifies inaccessible files.
8. Fileverge displays a verification summary.
9. User exports an HTML report if needed.

Expected outcome:

The user can determine whether the accessible contents of the backup match the original.

Fileverge must never describe an incomplete scan as a fully verified backup.

## 6.4 Compare Developer Projects

1. User selects two project directories.
2. User chooses Developer Project.
3. Fileverge applies configured exclusion patterns.
4. Fileverge compares remaining files.
5. User filters changed files.
6. User opens text comparisons.
7. User exports results if needed.

Expected outcome:

The developer can quickly identify relevant project changes.

---

# 7. Comparison Presets

Presets should simplify configuration.

## 7.1 General Comparison

Defaults:

- Include all accessible files.
- Scan recursively.
- Compare content.
- Identify missing files.
- Identify additional files.
- Report errors.

## 7.2 Backup Verification

Defaults:

- Include all accessible files.
- Verify content rather than relying on timestamps.
- Identify missing and additional files.
- Highlight unreadable files.
- Generate a verification-oriented report.
- Avoid metadata-only shortcuts that would incorrectly imply content verification.

## 7.3 Developer Project

Suggested exclusions:

- `.git/`
- `node_modules/`
- `dist/`
- `build/`
- `.next/`
- `coverage/`

Requirements:

- Exclusions must be configurable.
- Excluded items must be counted and reported.
- Users must be able to inspect the active exclusions.
- Fileverge must never silently exclude data.

---

# 8. Functional Requirements

## FR-01: File and Folder Selection

Support:

- File-to-file comparison.
- Folder-to-folder comparison.

Requirements:

- Native file selection dialogs.
- Native directory selection dialogs.
- Drag and drop where practical.
- Clearly displayed paths.
- Swap left and right locations.
- Clear and replace selections.
- Invalid selection handling.
- File-versus-folder validation.

The first version should not support comparing a file against a folder.

## FR-02: Recursive Scanning

The backend must:

- Enumerate files recursively.
- Preserve relative paths.
- Record file sizes.
- Record modification timestamps.
- Record relevant metadata.
- Handle nested directories.
- Handle empty directories.
- Detect inaccessible paths.
- Handle files disappearing during scanning.
- Report errors.

Directory entries must not be confused with file entries in result counts.

## FR-03: Content Comparison

Use the following comparison strategy:

1. Read metadata.
2. Compare file sizes.
3. If sizes differ, classify contents as different.
4. If sizes match, calculate SHA-256 hashes.
5. If hashes match, classify contents as identical.
6. If hashes differ, classify contents as different.

Important:

- Hashing must use streaming.
- Large files must not be loaded entirely into memory.
- Matching file sizes and timestamps are not proof of identical content.
- A file should only be marked identical when the required content verification succeeded.

## FR-04: Comparison Statuses

### Identical

The file exists on both sides and content verification succeeded.

### Different

The file exists on both sides but the contents differ.

### Only Left

The file exists on the left but not the right.

### Only Right

The file exists on the right but not the left.

### Unable to Compare

The application could not reliably verify the file.

Examples:

- Permission denied.
- File unavailable.
- Read failure.
- File changed during scanning.
- Unsupported filesystem condition.

Unable to Compare must never be treated as Identical.

### Metadata Difference

Metadata differences should be represented separately from content differences.

For example, files can have identical content but different modification timestamps.

The UI must distinguish these cases.

## FR-05: Result Summary

Display:

- Total files examined.
- Identical files.
- Different files.
- Files only on the left.
- Files only on the right.
- Files that could not be compared.
- Excluded files.
- Total bytes processed.
- Comparison duration.

Counts must be derived from actual comparison records.

The summary must distinguish between verified results and errors.

## FR-06: Results Table

Columns:

| Column         | Description                  |
| -------------- | ---------------------------- |
| Status         | Comparison status            |
| Name           | File name or relative path   |
| Left size      | Left file size               |
| Right size     | Right file size              |
| Left modified  | Left modification timestamp  |
| Right modified | Right modification timestamp |
| Details        | Explanation                  |

Requirements:

- Sort by filename.
- Sort by size.
- Sort by status.
- Search by filename or relative path.
- Filter by status.
- Open containing folder.
- Copy file paths.
- Inspect individual results.
- Efficiently render large result sets.

Use virtualization or an equivalent efficient rendering strategy.

## FR-07: Text Comparison

For supported text files:

- Side-by-side display.
- Added-line highlighting.
- Removed-line highlighting.
- Changed-line highlighting.
- Line numbers.
- Previous and next difference navigation.
- Filename and path display.
- Different line-ending support.
- Empty-file support.

Support common source-code, configuration, and text formats.

Do not attempt to semantically interpret every file format.

## FR-08: Binary Comparison

For binary files:

- Compare content.
- Display identical/different status.
- Display file sizes.
- Display hashes where available.
- Display relevant metadata.
- Explain why the files differ.

A full binary hex editor is not required in the MVP.

## FR-09: Progress and Cancellation

Show:

- Current scanning stage.
- Files scanned.
- Files processed.
- Bytes processed where available.
- Current operation.
- Overall progress when reliably calculable.

Users must be able to cancel comparisons.

Cancellation must stop pending work safely and preserve an appropriate cancelled state.

The UI must remain responsive.

## FR-10: Export

### CSV

Include:

- Relative path.
- Status.
- Left size.
- Right size.
- Left modification time.
- Right modification time.
- Hash information where available.
- Error details.

### HTML

Include:

- Comparison title.
- Date and time.
- Left and right locations.
- Selected preset.
- Comparison settings.
- Summary statistics.
- Result list.
- Verification errors.
- Excluded files.
- Completion status.

HTML reports must work in a normal browser without Fileverge installed.

Cancelled and incomplete comparisons must be explicitly marked.

## FR-11: Comparison History

Store:

- Comparison ID.
- Comparison title.
- Left location.
- Right location.
- Date.
- Comparison type.
- Preset.
- Completion status.
- Summary counts.
- Comparison settings.

Users should be able to rerun previous comparisons.

Historical results must never be represented as current filesystem state.

The MVP may store result records locally in SQLite, subject to reasonable storage limits and user-configurable history retention.

## FR-12: Settings

Support:

- Light theme.
- Dark theme.
- System theme.
- Default preset.
- Default exclusions.
- Comparison concurrency configuration.
- History retention.
- Export preferences.
- Keyboard shortcut reference.

Avoid exposing technical settings that most users do not need.

---

# 9. Desktop UI and Design Requirements

This is a core product requirement.

Fileverge must look and behave like a carefully designed desktop application.

It must not look like a generic SaaS dashboard placed inside a desktop window.

## 9.1 Design Direction

**Visual direction: precise, quiet, technical, restrained, and functional.**

The interface should communicate reliability and clarity.

Avoid:

- Generic SaaS dashboard layouts.
- Oversized hero sections.
- Excessive rounded cards.
- Floating decorative elements.
- Unnecessary gradients.
- Excessive glassmorphism.
- Random illustrations.
- Decorative charts.
- AI-generated-looking layouts.
- Excessive whitespace.
- Unnecessary badges.
- Large marketing-style headings in operational screens.
- Generic sidebar-plus-card templates.

Do not add components merely to make the interface appear more elaborate.

Every element must serve a user task.

## 9.2 Desktop Interaction

Use desktop conventions intentionally:

- Native file dialogs.
- Drag and drop.
- Resizable panels.
- Proper window sizing.
- Keyboard shortcuts.
- Context menus.
- Right-click actions.
- Tooltips where useful.
- Sortable tables.
- Copy-path actions.
- Open-containing-folder actions.
- Persistent comparison workspace.

The UI must adapt to window resizing.

Do not design only for a fixed screenshot size.

## 9.3 Application Structure

### Main Navigation

Keep navigation compact.

Include:

- New Comparison.
- History.
- Settings.

The comparison workspace should receive most of the available window area.

### New Comparison Screen

The central interaction is selecting two locations.

Use a balanced left/right layout.

Include:

- Left location.
- Right location.
- Browse action.
- Drag-and-drop target.
- Swap action.
- Preset selection.
- Start Comparison action.

Do not turn this into a marketing landing page.

### Comparison Workspace

Include:

- Comparison title.
- Selected locations.
- Progress information.
- Summary statistics.
- Search and filters.
- Results table.
- Details panel.
- Export action.

The results table should be the primary visual element.

### File Detail View

For text files, use a split comparison view.

For binary files, use a concise summary rather than displaying an empty editor.

## 9.4 Visual Hierarchy

Suggested status colors:

- Identical: green.
- Different: amber.
- Only on one side: blue.
- Unable to compare: red.
- Neutral information: grey.

Never communicate status using color alone.

Use readable labels and meaningful icons.

## 9.5 Typography and Spacing

- Use a desktop-friendly type scale.
- Use tabular numerals for sizes and counts.
- Use monospaced typography for paths, hashes, and code.
- Keep tables compact but readable.
- Use consistent spacing.
- Avoid oversized typography in operational screens.
- Avoid unnecessary rounded surfaces.

## 9.6 Themes

Support dark, light, and system themes.

Both modes must be designed intentionally.

Do not simply invert colors from one theme.

## 9.7 Visual Quality Bar

Fileverge should feel like a real utility someone would keep installed and use regularly.

Parked may serve as a reference for thoughtful desktop product philosophy, but Fileverge must have its own visual identity.

---

# 10. Information Architecture

## New Comparison

Default screen.

Allows users to select two locations and begin comparison.

## History

Displays previous comparison sessions.

Each item should communicate:

- Title.
- Locations.
- Date.
- Preset.
- Completion status.
- Result summary.

## Settings

Contains appearance, comparison defaults, exclusion rules, hashing behavior, history preferences, and keyboard shortcuts.

---

# 11. Naming and Brand Identity

## 11.1 Product Name

**Fileverge**

The user has selected this name.

However, name selection does not establish trademark, domain, or commercial availability.

The coding agent must perform the following research before final branding.

## 11.2 Name Validation

Search:

1. Exact name across the web.
2. Similar spellings.
3. Similar pronunciations.
4. Existing software products.
5. Desktop and mobile applications.
6. GitHub and GitLab projects.
7. Package registries.
8. Software companies.
9. Domain availability.
10. Relevant trademark databases.

Use:

- WIPO Global Brand Database: https://www.wipo.int/en/web/global-brand-database
- USPTO trademark search: https://www.uspto.gov/trademarks/search
- Relevant national trademark registers.
- General search engines.
- GitHub search.
- Domain registrar availability tools.

Research must identify:

- Exact matches.
- Similar names.
- Direct competitors.
- Unrelated businesses.
- Registered and pending trademarks.
- Potentially confusing marks.
- Domain availability.

Do not describe a name as legally cleared based only on search results.

Present findings and potential conflicts before finalizing the brand.

If significant conflicts are found, notify the user and recommend alternatives.

## 11.3 Logo Research

Before creating a logo:

1. Search existing Fileverge logos.
2. Search visually similar marks.
3. Examine direct competitors' application icons.
4. Identify overused design clichés.
5. Establish an original visual direction.
6. Document the design rationale.

Do not copy, trace, imitate, or closely reproduce existing logos.

## 11.4 Logo Design Direction

Preferred concept:

An original geometric symbol representing two distinct structures being compared and verified.

Possible visual elements:

- Two complementary geometric forms.
- A shared central structure.
- Negative space.
- A precise, recognizable silhouette.

Avoid:

- Generic folder-and-checkmark imagery.
- AI sparkles.
- Stock icons.
- Excessive gradients.
- Overly detailed symbols.
- Generic shield logos.

The design must work without the wordmark.

## 11.5 Required Branding Deliverables

Produce:

- Primary logo.
- Standalone symbol.
- Horizontal wordmark.
- Monochrome version.
- Light-background version.
- Dark-background version.
- Windows application icon.
- Linux application icon.
- Favicon.
- SVG source files.
- PNG exports at suitable sizes.

Maintain one source of truth for logo assets.

## 11.6 Logo Concepts

Generate at least three genuinely different concepts.

Each concept must include:

- Design rationale.
- Symbolism.
- Shape construction.
- Small-size legibility.
- Monochrome appearance.
- Light/dark compatibility.
- Similarity-risk assessment.

Do not present three color variations of the same logo as three concepts.

The user must approve the final concept before it becomes the official identity.

## 11.7 Brand Approval

The agent must:

1. Complete name research.
2. Complete logo research.
3. Present findings.
4. Present logo concepts.
5. Obtain approval for the final identity.
6. Generate final assets.
7. Integrate the approved assets.

Do not claim trademark clearance or legal availability.

Do not silently replace the selected name.

---

# 12. Technical Architecture

## 12.1 Technology Stack

| Layer            | Technology                                 |
| ---------------- | ------------------------------------------ |
| Desktop runtime  | Tauri 2                                    |
| Frontend         | React                                      |
| Language         | TypeScript                                 |
| Styling          | Tailwind CSS                               |
| Backend          | Rust                                       |
| Hashing          | SHA-256                                    |
| Local database   | SQLite                                     |
| Build tooling    | Vite                                       |
| State management | Lightweight state solution such as Zustand |

Use the proposed technologies only where they serve a real requirement.

Avoid unnecessary dependencies.

## 12.2 Architecture Overview

```text
Fileverge
│
├── Frontend
│   ├── Main Window
│   ├── New Comparison
│   ├── Comparison Workspace
│   ├── Results Table
│   ├── Text Diff Viewer
│   ├── History
│   └── Settings
│
├── Tauri Commands
│   ├── Select Locations
│   ├── Start Comparison
│   ├── Cancel Comparison
│   ├── Get Results
│   ├── Export Report
│   └── Manage History
│
├── Rust Backend
│   ├── Filesystem Scanner
│   ├── Manifest Builder
│   ├── File Matcher
│   ├── Content Hasher
│   ├── Comparison Engine
│   ├── Text Diff Engine
│   └── Report Generator
│
└── Local Storage
    ├── SQLite Database
    └── Application Settings
```

## 12.3 Backend Responsibilities

Rust handles:

- Filesystem scanning.
- Metadata extraction.
- Content hashing.
- File matching.
- Comparison classification.
- Text diff generation.
- Cancellation.
- Progress reporting.
- Report generation.

The frontend must not implement filesystem comparison logic.

## 12.4 Concurrency

- Use bounded concurrency.
- Avoid unlimited hashing tasks.
- Stream progress events.
- Support cancellation.
- Release resources after completion or cancellation.
- Avoid reading the same file repeatedly without reason.

## 12.5 Persistence

SQLite stores:

- Comparison sessions.
- Historical results.
- Comparison settings.
- Saved profiles.

Do not store full copies of compared files.

Do not unnecessarily persist file contents.

---

# 13. Data Model

## ComparisonSession

| Field           | Type      | Description                           |
| --------------- | --------- | ------------------------------------- |
| id              | UUID      | Unique ID                             |
| title           | String    | Display title                         |
| left_path       | String    | Left location                         |
| right_path      | String    | Right location                        |
| comparison_type | Enum      | File or folder                        |
| preset          | Enum      | General, backup, developer            |
| started_at      | Timestamp | Start time                            |
| completed_at    | Timestamp | Completion time                       |
| status          | Enum      | Running, completed, cancelled, failed |
| settings        | JSON      | Comparison configuration              |

## ComparisonResult

| Field          | Type      | Description             |
| -------------- | --------- | ----------------------- |
| id             | UUID      | Result ID               |
| session_id     | UUID      | Parent session          |
| relative_path  | String    | Relative path           |
| status         | Enum      | Comparison status       |
| left_size      | Integer   | Left size               |
| right_size     | Integer   | Right size              |
| left_modified  | Timestamp | Left modification time  |
| right_modified | Timestamp | Right modification time |
| left_hash      | String    | Left hash               |
| right_hash     | String    | Right hash              |
| error          | String    | Error details           |

Hash fields must be nullable when hashing was not completed.

## ComparisonSettings

- Preset.
- Exclusion patterns.
- Content comparison mode.
- Metadata comparison mode.
- Symlink policy.
- Case-matching policy.
- Hashing configuration.

Historical records must be clearly separated from live filesystem state.

---

# 14. Engineering Best Practices

These principles are mandatory implementation standards.

## 14.1 DRY — Don't Repeat Yourself

- Avoid duplicated business logic.
- Reuse components when they represent shared behavior.
- Centralize status definitions.
- Centralize path normalization.
- Centralize validation rules.
- Share appropriate types between frontend and backend.

Do not create abstractions merely because two pieces of code look similar.

## 14.2 KISS — Keep It Simple

- Prefer straightforward implementations.
- Avoid unnecessary architectural layers.
- Use explicit behavior.
- Keep functions understandable.
- Avoid clever abstractions.
- Keep configuration simple.

Choose the simplest implementation that meets reliability requirements.

## 14.3 YAGNI — You Aren't Gonna Need It

Do not build hypothetical future functionality.

Avoid premature implementation of:

- Cloud synchronization.
- Plugin systems.
- Multi-user architecture.
- AI integrations.
- Enterprise administration.
- Three-way comparison.
- Complex extension frameworks.
- Automatic synchronization.

Create sensible boundaries without implementing features that have no current requirement.

## 14.4 SOLID

Apply SOLID where it improves maintainability.

- Single Responsibility.
- Open/Closed.
- Liskov Substitution.
- Interface Segregation.
- Dependency Inversion.

Do not introduce interfaces or dependency injection everywhere merely to claim compliance.

## 14.5 Separation of Concerns

Separate:

- UI presentation.
- Application state.
- Tauri command handling.
- Filesystem access.
- Scanning.
- Hashing.
- Comparison classification.
- Text diffing.
- Report generation.
- Persistence.

The frontend should display and coordinate operations, not perform core comparison logic.

## 14.6 Type Safety

- Enable TypeScript strict mode.
- Avoid `any`.
- Use explicit enums or discriminated unions.
- Validate frontend/backend data boundaries.
- Use structured error types.
- Avoid loosely typed configuration.

## 14.7 Error Handling

- Never silently swallow errors.
- Never represent failed operations as successful.
- Provide actionable messages.
- Distinguish recoverable and fatal errors.
- Avoid exposing unnecessary private filenames in diagnostics.
- Keep error representation consistent.

## 14.8 Testing

Prioritize:

- Unit tests.
- Path-matching tests.
- Hashing tests.
- Filesystem fixture tests.
- Cancellation tests.
- Error-handling tests.
- Integration tests.
- Important UI workflow tests.

Critical classification behavior must be tested automatically.

## 14.9 Security

- Follow least privilege.
- Validate filesystem paths.
- Avoid unsafe Rust unless necessary.
- Document unavoidable unsafe code.
- Never execute compared files.
- Never follow symbolic links by default.
- Audit Tauri capabilities and command permissions.
- Avoid unnecessary dependencies.

## 14.10 Dependency Discipline

Before adding a dependency:

1. Check whether existing dependencies already provide the functionality.
2. Evaluate maintenance activity.
3. Evaluate security and licensing.
4. Consider bundle-size impact.
5. Confirm a genuine requirement exists.

Do not add a package for a trivial helper function.

## 14.11 Performance

- Use streaming for large files.
- Bound concurrency.
- Avoid unnecessary reads.
- Virtualize large result tables.
- Keep the interface responsive.
- Support cancellation.
- Release resources correctly.

Optimize using measurements rather than assumptions.

## 14.12 Maintainability

- Use descriptive names.
- Keep functions focused.
- Avoid enormous files.
- Avoid premature abstraction.
- Centralize configuration.
- Document non-obvious decisions.
- Remove dead code.
- Remove unused dependencies.

Comments should explain why something is necessary, not repeat what the code already says.

## 14.13 Accessibility

- Support keyboard navigation.
- Provide visible focus states.
- Do not rely on color alone.
- Maintain readable contrast.
- Use meaningful labels.
- Support reasonable text scaling.
- Respect reduced-motion preferences.

## 14.14 Code Quality Gates

Before considering a feature complete, run relevant:

- Formatter.
- Linter.
- Type checker.
- Rust compiler checks.
- Unit tests.
- Integration tests.
- Production build.

Do not suppress warnings without understanding them.

Do not leave nonfunctional features hidden behind polished UI.

## 14.15 Documentation

Maintain:

- README.
- Development setup.
- Architecture overview.
- Testing instructions.
- Build instructions.
- Release instructions.
- Architectural decision records when useful.

Documentation must reflect the actual implementation.

## 14.16 Core Development Rule

**Optimize for correctness, clarity, reliability, and maintainability—not lines of code or the number of features implemented.**

A smaller, well-tested implementation is preferable to a large architecture full of unnecessary abstractions.

---

# 15. Security and Privacy

Fileverge operates on user-selected filesystem locations.

Requirements:

- No account required.
- No cloud processing.
- No file uploads.
- No external service required.
- No unnecessary telemetry.
- No telemetry containing file contents or sensitive paths.
- No unnecessary elevated privileges.
- No execution of compared files.
- No modification of source files.
- No following symbolic links by default.

The comparison engine must not require write access to compared locations.

---

# 16. Edge Cases and Error Handling

The comparison engine must account for:

1. Empty files.
2. Empty directories.
3. Very large files.
4. Deeply nested directories.
5. Duplicate filenames in separate directories.
6. Unicode filenames.
7. Different filename casing.
8. Permission-denied files.
9. Broken symbolic links.
10. Symbolic links outside the selected directory.
11. Files deleted during scanning.
12. Files modified during hashing.
13. Unsupported file types.
14. Timestamp precision differences.
15. Resource exhaustion.
16. Cancellation during scanning.
17. Cancellation during hashing.
18. Unavailable paths.
19. Network-mounted directories.
20. Special filesystem entries.

## 16.1 Symbolic Links

Do not follow symbolic links by default.

Identify them and report that they were skipped.

This avoids recursive loops and accidental traversal outside selected locations.

## 16.2 Files Changing During Comparison

If a file changes during reading, do not present an unreliable result as verified.

Attempt a safe recheck where practical or classify it as Unable to Compare.

## 16.3 Case Sensitivity

Do not blindly lowercase every path.

Use an explicit path-matching policy that respects filesystem differences and reports potential case-only collisions.

---

# 17. Performance Requirements

Performance targets should be based on actual testing.

The application must:

- Stream large files.
- Avoid loading complete file trees into the frontend.
- Use efficient result retrieval.
- Virtualize large tables.
- Provide cancellation.
- Show meaningful progress.
- Limit concurrent reads.
- Avoid unnecessary hashing when file sizes already differ.

Test with:

- Small folders.
- Large folders.
- Deeply nested folders.
- Thousands of small files.
- A few very large files.
- Mixed file types.
- External drives.
- Permission-restricted folders.

Record:

- Scan time.
- Hashing time.
- Memory usage.
- Cancellation responsiveness.
- UI responsiveness.

---

# 18. Testing Requirements

## 18.1 Comparison Engine Tests

Create controlled fixtures containing:

- Identical files.
- Different files with identical sizes.
- Different files with different sizes.
- Missing files.
- Additional files.
- Empty files.
- Unicode filenames.
- Nested directories.
- Duplicate filenames in separate folders.
- Unreadable files.
- Symbolic links.
- Files changing during comparison.

Expected classifications must be explicitly defined.

## 18.2 UI Tests

Verify:

- File selection.
- Folder selection.
- Invalid selections.
- Starting comparisons.
- Cancelling comparisons.
- Filtering.
- Sorting.
- Opening details.
- Exporting reports.
- Changing themes.
- Resizing windows.

## 18.3 Cross-Platform Tests

Test Windows and Linux behavior.

Pay attention to:

- Path handling.
- Case sensitivity.
- Permissions.
- Symlink behavior.
- Timestamp precision.
- Packaging.

## 18.4 Reliability Tests

Verify that:

- Failed comparisons do not appear completed.
- Cancelled comparisons are clearly marked.
- Unreadable files are never marked identical.
- Reports preserve comparison status.
- Historical results are not represented as current filesystem state.

---

# 19. Acceptance Criteria

The MVP is ready when all of the following are satisfied.

## Core Comparison

- [ ] Compare two individual files.
- [ ] Compare two folders recursively.
- [ ] Identify identical content.
- [ ] Identify different content.
- [ ] Identify files only on the left.
- [ ] Identify files only on the right.
- [ ] Identify unverifiable files.
- [ ] Handle nested directories.

## User Experience

- [ ] Native file selection.
- [ ] Native folder selection.
- [ ] Progress reporting.
- [ ] Cancellation.
- [ ] Search.
- [ ] Filtering.
- [ ] Text comparison.
- [ ] Binary comparison summaries.
- [ ] Keyboard and mouse interactions.

## Export

- [ ] CSV export.
- [ ] HTML export.
- [ ] Comparison settings included.
- [ ] Incomplete results clearly marked.

## Reliability

- [ ] No source modifications.
- [ ] Streaming for large files.
- [ ] Unreadable files never marked identical.
- [ ] Cancellation works reliably.
- [ ] Windows and Linux tests pass.

## Design

- [ ] No generic SaaS dashboard appearance.
- [ ] Main workflow understandable without instructions.
- [ ] Results table handles large result sets.
- [ ] Responsive desktop window layout.
- [ ] Coherent dark and light themes.
- [ ] Keyboard navigation.
- [ ] Distinct Fileverge visual identity.

---

# 20. Development Roadmap

## Phase 0 — Brand Validation and Design

Before final branding:

- Research Fileverge name conflicts.
- Check domain availability.
- Search trademark databases.
- Research existing logos.
- Establish design direction.
- Produce three logo concepts.
- Obtain user approval.

Brand research must not block development of the internal comparison engine.

Use a neutral working application identity until approval.

## Phase 1 — Foundation

- Set up Tauri 2.
- Set up React, TypeScript, and Tailwind.
- Establish project structure.
- Create Rust comparison module.
- Implement file and folder selection.
- Implement recursive scanning.
- Implement manifest generation.
- Implement relative-path matching.
- Implement SHA-256 hashing.
- Implement comparison statuses.
- Create automated fixtures.

Deliverable: Working comparison engine.

## Phase 2 — Comparison Workspace

- Build new comparison screen.
- Build results workspace.
- Implement summary statistics.
- Implement results table.
- Implement search and filters.
- Implement progress reporting.
- Implement cancellation.
- Implement error handling.

Deliverable: Users can compare folders and inspect results.

## Phase 3 — File Inspection

- Implement text-file detection.
- Implement side-by-side text diff.
- Implement line highlighting.
- Implement difference navigation.
- Implement binary summaries.
- Implement detail panels.

Deliverable: Users can understand supported differences.

## Phase 4 — Reports and History

- Implement CSV export.
- Implement HTML export.
- Implement comparison history.
- Implement saved settings.
- Implement presets.
- Implement exclusion rules.

Deliverable: Repeatable comparisons and shareable reports.

## Phase 5 — Release Preparation

- Windows packaging.
- Linux packaging.
- Large-folder testing.
- External-drive testing.
- Edge-case testing.
- Error-message refinement.
- UI refinement.
- Branding integration.
- Documentation.
- Release notes.

Deliverable: Public MVP release.

---

# 21. Success Metrics

Evaluate Fileverge using usability, reliability, and repeat usage.

| Metric                                     | Initial target                          |
| ------------------------------------------ | --------------------------------------- |
| First comparison setup                     | Under 30 seconds                        |
| Controlled test classification accuracy    | 100%                                    |
| Accidental source modifications            | Zero                                    |
| Unreadable files silently marked identical | Zero                                    |
| Cancellation reliability                   | Reliable across scan and hash stages    |
| First-time usability                       | Basic comparison without assistance     |
| Report accuracy                            | Counts match underlying results         |
| Repeat usage                               | Users return for subsequent comparisons |

Do not optimize solely for downloads.

The important question is whether people trust Fileverge enough to use it when checking important files.

---

# 22. Risks and Mitigation

| Risk                                       | Mitigation                                         |
| ------------------------------------------ | -------------------------------------------------- |
| Established competitors have more features | Focus on verification-first usability              |
| Large directories are slow                 | Streaming, bounded concurrency, efficient scanning |
| Metadata differences cause confusion       | Separate metadata and content results              |
| Files change during scanning               | Detect instability and report uncertainty          |
| Filesystem behavior differs                | Explicit platform-aware path policies              |
| Feature creep                              | Keep synchronization out of scope                  |
| Generic visual design                      | Design around the comparison workspace             |
| Incorrect verification claims              | Explicitly report skipped and unreadable files     |
| Name or logo conflicts                     | Mandatory pre-branding research                    |

---

# 23. Product Decisions to Preserve

1. Fileverge is a desktop application, not a web application wrapped in a window.
2. Fileverge is local-first.
3. Fileverge does not require accounts.
4. Fileverge does not depend on AI.
5. Fileverge is read-only.
6. Fileverge compares individual files and folders.
7. Fileverge prioritizes content verification.
8. Fileverge supports everyday users, developers, and backup users.
9. Fileverge prioritizes clarity over feature quantity.
10. Fileverge has its own visual identity.
11. Fileverge is not a synchronization or backup-management product.
12. Reliability takes priority over decorative functionality.
13. DRY, KISS, YAGNI, and appropriate SOLID principles must guide implementation.
14. No premature abstractions or unnecessary dependencies.
15. No generic AI-generated-looking interface.

---

# 24. Final Product Definition

Fileverge is a local-first desktop application that compares files and folders, verifies content, identifies missing or modified files, and explains differences through a focused, read-only interface.

Its purpose is not to become another oversized file-management suite.

It is to become the tool people open when they need a trustworthy answer about whether two copies of their files actually match.

**Fileverge should feel like a carefully engineered desktop utility: precise, quiet, responsive, understandable, and useful.**

Build the comparison engine correctly. Make the results exceptionally clear. Keep the architecture maintainable. Give the product a distinct identity.

No unnecessary AI. No generic dashboard. No feature bloat. No operations that modify the user's files.
