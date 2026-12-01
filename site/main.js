// Fills in the download links, sizes and checksums from the latest GitHub
// release. Every link already points to the release page in the HTML, so if
// this script or the request fails, the page still works.
const REPO = "SamisDone/Fileverge";
const RELEASES = `https://github.com/${REPO}/releases/latest`;

// Matched by suffix, so a new version needs no change here.
const KINDS = {
  exe: /_x64-setup\.exe$/,
  appimage: /\.AppImage$/,
  deb: /\.deb$/,
};

const HERO = {
  windows: { kind: "exe", label: "Download for Windows", system: "Windows 10 and 11" },
  linux: { kind: "appimage", label: "Download for Linux", system: "AppImage for 64-bit Linux" },
};

function detectSystem() {
  const ua = navigator.userAgent;
  if (/Android|iPhone|iPad|iPod|Mobile/i.test(ua)) return "other";
  const platform = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || ua;
  if (/Win/i.test(platform)) return "windows";
  if (/Linux|X11/i.test(platform) && !/CrOS/i.test(ua)) return "linux";
  return "other";
}

function formatSize(bytes) {
  return `${(bytes / 1048576).toFixed(1)} MB`;
}

function formatDate(iso) {
  return new Date(iso).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric" });
}

// The release workflow writes one "<sha256>  <file name>" line per file.
function readChecksums(body) {
  const sums = {};
  for (const match of (body || "").matchAll(/^([0-9a-f]{64})\s+\*?(\S+)\s*$/gim)) {
    sums[match[2]] = match[1].toLowerCase();
  }
  return sums;
}

function setAll(selector, apply) {
  document.querySelectorAll(selector).forEach(apply);
}

const system = detectSystem();
const heroButton = document.getElementById("hero-download");
const heroMeta = document.getElementById("hero-meta");

if (system === "other") {
  heroButton.textContent = "See downloads";
  heroButton.href = "#download";
  heroMeta.textContent = "Fileverge is a desktop app for Windows and Linux.";
  heroMeta.hidden = false;
} else {
  heroButton.textContent = HERO[system].label;
}

async function loadRelease() {
  const response = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
    headers: { Accept: "application/vnd.github+json" },
  });
  if (!response.ok) throw new Error(`GitHub answered ${response.status}`);
  return response.json();
}

function showRelease(release) {
  const version = release.tag_name.replace(/^v/, "");
  const sums = readChecksums(release.body);
  const files = {};
  for (const [kind, pattern] of Object.entries(KINDS)) {
    const asset = release.assets.find((a) => pattern.test(a.name));
    if (asset) files[kind] = { ...asset, sha: sums[asset.name] };
  }

  for (const [kind, file] of Object.entries(files)) {
    setAll(`[data-asset="${kind}"]`, (a) => {
      a.href = file.browser_download_url;
    });
    setAll(`[data-name="${kind}"]`, (el) => {
      el.textContent = file.name;
    });
    setAll(`[data-size="${kind}"]`, (el) => {
      el.textContent = formatSize(file.size);
    });
    setAll(`[data-sha="${kind}"]`, (el) => {
      el.textContent = file.sha || "";
    });
    setAll(`[data-meta="${kind}"]`, (el) => {
      // Without a checksum the row would be empty, so it is left out.
      if (!file.sha) {
        const hash = el.querySelector(".hash");
        hash.previousElementSibling.remove();
        hash.remove();
      }
      el.hidden = false;
    });
  }

  const line = document.getElementById("release-line");
  line.textContent = `Version ${version}, released ${formatDate(release.published_at)}. `;
  const notes = document.createElement("a");
  notes.href = release.html_url;
  notes.textContent = "Release notes";
  line.append(notes);
  line.hidden = false;

  if (system !== "other" && files[HERO[system].kind]) {
    const file = files[HERO[system].kind];
    heroButton.href = file.browser_download_url;
    heroMeta.textContent = `Version ${version} · ${formatSize(file.size)} · ${HERO[system].system}`;
    heroMeta.hidden = false;
  }
}

loadRelease()
  .then(showRelease)
  .catch(() => {
    heroButton.href = system === "other" ? "#download" : RELEASES;
    document.getElementById("release-fallback").hidden = false;
  });

const status = document.getElementById("copy-status");
document.addEventListener("click", async (event) => {
  const button = event.target.closest("[data-copy]");
  if (!button) return;
  const hash = document.querySelector(`[data-sha="${button.dataset.copy}"]`).textContent;
  try {
    await navigator.clipboard.writeText(hash);
    button.textContent = "Copied";
    status.textContent = "Checksum copied.";
  } catch {
    status.textContent = "Copying failed. Select the checksum and copy it instead.";
  }
  setTimeout(() => {
    button.textContent = "Copy";
  }, 2000);
});
