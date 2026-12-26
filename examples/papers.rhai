#!/usr/bin/env -S fox run
// Usage: papers.rhai <list.tsv> <directory>
// Downloads the PDFs of a list with the columns file, url, before and button.
// button is the selector of the download button, before is one to click first, such as a cookie banner, or empty.
// Runs alone first. Then it asks a human once per site that failed, and tries that site again.
// Run it again to continue: files that are already there are skipped.

fn fetch(paper, dir) {
    try {
        let page = open(paper.url);
        if paper.before != "" {
            // A banner that was answered before does not come back.
            try { page.click(paper.before); } catch { }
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
    if paper.file in names { throw `the name ${paper.file} is in the list twice`; }
    names.push(paper.file);
}

let page = open("about:blank");
let failed = [];
for paper in papers {
    if !exists(`${dir}/${paper.file}`) && !fetch(paper, dir) { failed.push(paper); }
}

let asked = [];
let missing = [];
for paper in failed {
    let site = paper.url.split("/")[2];
    if !(site in asked) {
        asked.push(site);
        try { open(paper.url); } catch (error) { print(`${site}: ${error}`); }
        page.handoff(`${site} did not give ${paper.file}. Sign in there if it asks.`);
    }
    if !fetch(paper, dir) { missing.push(paper.file); }
}

print(`${papers.len() - missing.len()} of ${papers.len()} papers are in ${dir}`);
if missing.len() > 0 { throw `missing: ${missing}`; }
