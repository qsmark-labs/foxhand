// Command fixture serves the local test site: a login, a form with live state and three ways to get a PDF.
package main

import (
	"bytes"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"flag"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"strings"
	"sync/atomic"
)

const page = `<!doctype html><title>Invoices</title>
<h1>Invoices</h1><p id=nonce>%s</p>
<label>Month <input id=month></label><label>Note <input id=note></label>
<button id=search>Search</button><div id=results></div>
<script>
search.onclick = () => {
  results.innerHTML = '<p class=result>Invoice ' + month.value + '</p>' +
    '<a id=attachment href="/attachment">Download attachment</a> <button id=blob>Download blob</button> <a id=inline href="/inline">Open PDF</a>';
  blob.onclick = async () => { const b = await (await fetch("/inline")).blob();
    const a = document.createElement("a"); a.href = URL.createObjectURL(b); a.download = "blob.pdf"; a.click(); }; };
</script>`

func pdf() []byte {
	var b bytes.Buffer
	b.WriteString("%PDF-1.4\n")
	var offsets []int
	for i, o := range []string{
		"<</Type/Catalog/Pages 2 0 R>>", "<</Type/Pages/Kids[3 0 R]/Count 1>>",
		"<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>",
	} {
		offsets = append(offsets, b.Len())
		fmt.Fprintf(&b, "%d 0 obj%sendobj\n", i+1, o)
	}
	xref := b.Len()
	b.WriteString("xref\n0 4\n0000000000 65535 f \n")
	for _, o := range offsets {
		fmt.Fprintf(&b, "%010d 00000 n \n", o)
	}
	fmt.Fprintf(&b, "trailer<</Size 4/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n", xref)
	return b.Bytes()
}

func main() {
	addr := flag.String("addr", "127.0.0.1:0", "listen address")
	flag.Parse()
	file, cookie := pdf(), rand.Text()

	gated := func(h http.HandlerFunc) http.HandlerFunc {
		return func(w http.ResponseWriter, r *http.Request) {
			if c, err := r.Cookie("sid"); err != nil || c.Value != cookie {
				http.Error(w, "login required", http.StatusUnauthorized)
				return
			}
			h(w, r)
		}
	}
	send := func(disposition string) http.HandlerFunc {
		return func(w http.ResponseWriter, _ *http.Request) {
			w.Header().Set("Content-Type", "application/pdf")
			w.Header().Set("Content-Disposition", disposition)
			w.Write(file)
		}
	}
	http.HandleFunc("GET /login", func(w http.ResponseWriter, _ *http.Request) {
		fmt.Fprint(w, `<!doctype html><title>Login</title><form method=post><label>User <input id=user name=user></label><button id=signin>Sign in</button></form>`)
	})
	// A page that tells the site what a human did in it.
	var seen atomic.Value
	seen.Store("")
	http.HandleFunc("GET /seen", func(w http.ResponseWriter, _ *http.Request) { fmt.Fprintln(w, seen.Load()) })
	http.HandleFunc("POST /seen", func(_ http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		seen.Store(string(body))
	})
	http.HandleFunc("GET /form", func(w http.ResponseWriter, _ *http.Request) {
		fmt.Fprint(w, `<!doctype html><title>Form</title><body style="margin:0;height:3000px;background:green">
<input id=text style="position:absolute;left:20px;top:20px;width:300px"><button id=go style="position:absolute;left:20px;top:80px;width:200px">Go</button>
<script>let last; const tell = (body) => last = Promise.resolve(last).then(() => fetch("/seen", {method: "POST", body})); // In order.

document.getElementById("text").oninput = (e) => tell(e.target.value); go.onclick = () => tell("clicked"); onscroll = () => scrollY > 100 && tell("scrolled")</script>`)
	})
	http.HandleFunc("POST /login", func(w http.ResponseWriter, r *http.Request) {
		http.SetCookie(w, &http.Cookie{Name: "sid", Value: cookie, HttpOnly: true, Path: "/"})
		http.Redirect(w, r, "/invoices", http.StatusSeeOther)
	})
	http.HandleFunc("GET /invoices", gated(func(w http.ResponseWriter, _ *http.Request) { fmt.Fprintf(w, page, rand.Text()) }))
	http.HandleFunc("GET /attachment", gated(send(`attachment; filename="invoice.pdf"`)))
	http.HandleFunc("GET /inline", gated(send("inline")))
	http.HandleFunc("GET /public", send(`attachment; filename="paper.pdf"`))
	http.HandleFunc("GET /public-inline", send("inline"))
	http.HandleFunc("GET /paper/{kind}", func(w http.ResponseWriter, r *http.Request) {
		kind, body := r.PathValue("kind"), "The download is gone."
		switch {
		case kind == "attachment":
			body = `<a id=pdf href="/public">Download PDF</a>`
		case kind == "covered":
			body = `<a id=pdf href="/public">Download PDF</a><div style="position:fixed;inset:0;background:white">
				<button id=accept onclick="const link = pdf; document.body.innerHTML = ''; setTimeout(() => document.body.append(link), 1000)">Accept cookies</button></div>`
		case kind == "tab":
			body = `<a id=pdf href="/public-inline" target=_blank>View PDF</a>`
		case strings.HasPrefix(kind, "member"):
			body = `<form method=post action=/login><button id=signin>Sign in to download</button></form>`
			if c, err := r.Cookie("sid"); err == nil && c.Value == cookie {
				body = `<a id=pdf href="/attachment">Download PDF</a>`
			}
		}
		fmt.Fprint(w, "<!doctype html><title>Paper</title>", body)
	})
	l, err := net.Listen("tcp", *addr)
	if err != nil {
		log.Fatal(err)
	}
	sum := sha256.Sum256(file)
	fmt.Printf("url=http://%s sha256=%s\n", l.Addr(), hex.EncodeToString(sum[:]))
	log.Fatal(http.Serve(l, nil))
}
