// Verifier prüft ein Studytech-Archiv ohne Schlüssel und ohne Fremdmodule.
// Aufruf: verifier <archiv.tar>
package main

import (
	"archive/tar"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"sort"
)

type Record struct {
	ID     string `json:"id"`
	SHA256 string `json:"sha256"`
}

type Manifest struct {
	StudyID       string   `json:"study_id"`
	CreatedAt     string   `json:"created_at"`
	EventCount    int      `json:"event_count"`
	SchemaVersion string   `json:"schema_version"`
	MerkleRoot    string   `json:"merkle_root"`
	Records       []Record `json:"records"`
}

func leafHash(b []byte) [32]byte {
	h := sha256.New()
	h.Write([]byte{0})
	h.Write(b)
	var out [32]byte
	copy(out[:], h.Sum(nil))
	return out
}

func nodeHash(l, r [32]byte) [32]byte {
	h := sha256.New()
	h.Write([]byte{1})
	h.Write(l[:])
	h.Write(r[:])
	var out [32]byte
	copy(out[:], h.Sum(nil))
	return out
}

func merkleRoot(leaves [][32]byte) [32]byte {
	if len(leaves) == 0 {
		return [32]byte{}
	}
	level := leaves
	for len(level) > 1 {
		next := make([][32]byte, 0, (len(level)+1)/2)
		for i := 0; i < len(level); i += 2 {
			if i+1 < len(level) {
				next = append(next, nodeHash(level[i], level[i+1]))
			} else {
				next = append(next, level[i])
			}
		}
		level = next
	}
	return level[0]
}

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: verifier <archive.tar>")
		os.Exit(2)
	}
	f, err := os.Open(os.Args[1])
	if err != nil {
		fail("open: %v", err)
	}
	defer f.Close()

	tr := tar.NewReader(f)
	var manifest *Manifest
	records := map[string][]byte{}

	for {
		hdr, err := tr.Next()
		if err == io.EOF {
			break
		}
		if err != nil {
			fail("tar: %v", err)
		}
		body, err := io.ReadAll(tr)
		if err != nil {
			fail("read %s: %v", hdr.Name, err)
		}
		switch {
		case hdr.Name == "manifest.json":
			var m Manifest
			if err := json.Unmarshal(body, &m); err != nil {
				fail("manifest: %v", err)
			}
			manifest = &m
		case len(hdr.Name) > 9 && hdr.Name[:8] == "records/":
			id := hdr.Name[8 : len(hdr.Name)-5]
			records[id] = body
		}
	}

	if manifest == nil {
		fail("manifest.json fehlt")
	}
	problems := []string{}

	if len(records) != manifest.EventCount {
		problems = append(problems, fmt.Sprintf("Ereigniszahl: manifest=%d archiv=%d", manifest.EventCount, len(records)))
	}

	ids := make([]string, 0, len(records))
	for id := range records {
		ids = append(ids, id)
	}
	sort.Strings(ids)

	leaves := make([][32]byte, 0, len(ids))
	meta := map[string]Record{}
	for _, r := range manifest.Records {
		meta[r.ID] = r
	}
	for _, id := range ids {
		sum := sha256.Sum256(records[id])
		got := hex.EncodeToString(sum[:])
		m, ok := meta[id]
		if !ok {
			problems = append(problems, "nicht im Manifest: "+id)
			continue
		}
		if m.SHA256 != got {
			problems = append(problems, "Hash weicht ab: "+id)
			continue
		}
		leaves = append(leaves, leafHash(records[id]))
	}
	for _, r := range manifest.Records {
		if _, ok := records[r.ID]; !ok {
			problems = append(problems, "Record fehlt: "+r.ID)
		}
	}

	root := merkleRoot(leaves)
	rootHex := hex.EncodeToString(root[:])
	if rootHex != manifest.MerkleRoot {
		problems = append(problems, fmt.Sprintf("Merkle-Root: berechnet %s manifest %s", rootHex, manifest.MerkleRoot))
	}

	if len(problems) > 0 {
		fmt.Printf("FAIL events=%d\n", len(records))
		for _, p := range problems {
			fmt.Println("  -", p)
		}
		os.Exit(1)
	}
	fmt.Printf("OK events=%d merkle=%s\n", len(records), rootHex)
}

func fail(format string, args ...any) {
	fmt.Fprintf(os.Stderr, format+"\n", args...)
	os.Exit(2)
}
