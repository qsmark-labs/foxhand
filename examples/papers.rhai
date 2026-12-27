#!/usr/bin/env -S fox run
// Usage: papers.rhai <list.tsv> <directory>
// Downloads the PDFs of a list with the columns file, url, before and button.
// button is the selector of the download button, before is one to click first, such as a cookie banner, or empty.
// Runs alone first, on up to 6 browsers of about 250 MB each. Then it asks a human once per site that failed, and tries that site again.
// Run it again to continue: files that are already there are skipped.

fn fetch(page, paper, dir) {
    try {
        page.open(paper.url);
        if paper.before != "" {
            // Some sites load the page again after the answer, and do not ask a second time.
            try { page.click(paper.before); page.wait(paper.button); } catch { }
        }
        page.download(paper.button, `${dir}/${paper.file}`);
        print(`saved  ${paper.file}`);
        return true;
    } catch (error) {
        print(`failed ${paper.file}: ${error}`);
        return false;
    }
}

let papers = read_tsv(args[0]);
let dir = args[1];

// The names may come from web pages, so none may point outside the directory.
let names = [];
for paper in papers {
    if paper.file in ["", ".", ".."] || paper.file.contains("/") { throw `bad file name: '${paper.file}'`; }
    if paper.url.split("/").len() < 4 { throw `not a full URL for ${paper.file}: ${paper.url}`; }
    if paper.file in names { throw `the name ${paper.file} is in the list twice`; }
    names.push(paper.file);
}

let wanted = papers.filter(|paper| !exists(`${dir}/${paper.file}`));
let failed = parallel(wanted, 6, |page, paper| if fetch(page, paper, dir) { () } else { paper });
failed.retain(|paper| paper != ());

let page = if failed.len() > 0 { open("about:blank") };
let asked = [];
let missing = [];
for paper in failed {
    let site = paper.url.split("/")[2];
    if !(site in asked) {
        asked.push(site);
        page.open("about:blank");
        try { page.open(paper.url); } catch (error) { print(`${site}: ${error}`); }
        page.handoff(`${site} did not give ${paper.file}. Sign in there if it asks.`);
    }
    if !fetch(page, paper, dir) { missing.push(paper.file); }
}

print(`${papers.len() - missing.len()} of ${papers.len()} papers are in ${dir}`);
if missing.len() > 0 { throw `missing: ${missing}`; }
