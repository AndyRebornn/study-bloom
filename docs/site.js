const version = document.getElementById("version");
fetch("https://api.github.com/repos/AndyRebornn/study-bloom/releases/latest")
  .then((response) => response.ok ? response.json() : null)
  .then((release) => {
    if (release && typeof release.tag_name === "string") version.textContent = release.tag_name;
  })
  .catch(() => {});
const platform = navigator.userAgentData?.platform || navigator.platform || "";
if (/win/i.test(platform)) document.getElementById("windows").classList.add("recommended");
if (/mac/i.test(platform)) document.getElementById("macos").classList.add("recommended");
