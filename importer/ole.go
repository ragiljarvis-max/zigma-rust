package importer

import (
	"encoding/binary"
	"errors"
	"fmt"
	"strings"
	"unicode/utf16"
)

// Pembaca OLE2 / Compound File Binary minimal.
// Dipakai hanya untuk mengambil stream "Workbook" (atau "Book") dari file .xls
// agar record FORMULA bisa dibaca (library xlsReader melewati record itu).

const oleHeaderSize = 512

type oleEntry struct {
	Name  string
	Type  byte
	Start uint32
	Size  uint32
}

type oleReader struct {
	data       []byte
	sectorSize int
	miniSize   int
	fat        []uint32
	miniFat    []uint32
	miniStream []byte
	entries    []oleEntry
}

func openOLE(data []byte) (*oleReader, error) {
	if len(data) < oleHeaderSize {
		return nil, errors.New("OLE: file terlalu kecil")
	}
	sig := []byte{0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1}
	if !strings.HasPrefix(string(data[:8]), string(sig)) {
		return nil, errors.New("OLE: signature tidak cocok")
	}
	sectorShift := binary.LittleEndian.Uint16(data[30:32])
	miniShift := binary.LittleEndian.Uint16(data[32:34])
	if sectorShift < 7 || sectorShift > 14 {
		return nil, fmt.Errorf("OLE: sector shift tidak valid (%d)", sectorShift)
	}
	o := &oleReader{
		data:       data,
		sectorSize: 1 << sectorShift,
		miniSize:   1 << miniShift,
	}
	numFat := binary.LittleEndian.Uint32(data[44:48])
	firstDir := binary.LittleEndian.Uint32(data[48:52])
	firstMiniFat := binary.LittleEndian.Uint32(data[60:64])
	numMiniFat := binary.LittleEndian.Uint32(data[64:68])
	firstDifat := binary.LittleEndian.Uint32(data[68:72])
	numDifat := binary.LittleEndian.Uint32(data[72:76])

	// DIFAT: 109 entri di header, lanjutan di sektor DIFAT.
	fatSectors := make([]uint32, 0, numFat)
	for i := 0; i < 109 && uint32(len(fatSectors)) < numFat; i++ {
		v := binary.LittleEndian.Uint32(data[76+i*4 : 80+i*4])
		if v >= 0xFFFFFFFA {
			continue
		}
		fatSectors = append(fatSectors, v)
	}
	next := firstDifat
	for i := uint32(0); i < numDifat && next < 0xFFFFFFFA; i++ {
		sec, err := o.sector(next)
		if err != nil {
			break
		}
		per := o.sectorSize/4 - 1
		for j := 0; j < per && uint32(len(fatSectors)) < numFat; j++ {
			v := binary.LittleEndian.Uint32(sec[j*4 : j*4+4])
			if v >= 0xFFFFFFFA {
				continue
			}
			fatSectors = append(fatSectors, v)
		}
		next = binary.LittleEndian.Uint32(sec[per*4 : per*4+4])
	}

	// FAT
	for _, fs := range fatSectors {
		sec, err := o.sector(fs)
		if err != nil {
			return nil, err
		}
		for i := 0; i+4 <= len(sec); i += 4 {
			o.fat = append(o.fat, binary.LittleEndian.Uint32(sec[i:i+4]))
		}
	}

	// MiniFAT
	if firstMiniFat < 0xFFFFFFFA && numMiniFat > 0 {
		chain, err := o.chain(firstMiniFat)
		if err == nil {
			for _, s := range chain {
				sec, err := o.sector(s)
				if err != nil {
					continue
				}
				for i := 0; i+4 <= len(sec); i += 4 {
					o.miniFat = append(o.miniFat, binary.LittleEndian.Uint32(sec[i:i+4]))
				}
			}
		}
	}

	// Direktori
	dirChain, err := o.chain(firstDir)
	if err != nil {
		return nil, err
	}
	var dir []byte
	for _, s := range dirChain {
		sec, err := o.sector(s)
		if err != nil {
			return nil, err
		}
		dir = append(dir, sec...)
	}
	for i := 0; i+128 <= len(dir); i += 128 {
		e := dir[i : i+128]
		nameLen := int(binary.LittleEndian.Uint16(e[64:66]))
		if nameLen < 2 || nameLen > 64 {
			continue
		}
		name := decodeUTF16(e[:nameLen-2])
		typ := e[66]
		start := binary.LittleEndian.Uint32(e[116:120])
		size := binary.LittleEndian.Uint32(e[120:124])
		o.entries = append(o.entries, oleEntry{Name: name, Type: typ, Start: start, Size: size})
	}

	// Mini stream = isi Root Entry.
	for _, e := range o.entries {
		if e.Type == 5 {
			if e.Size > 0 {
				chain, err := o.chain(e.Start)
				if err == nil {
					var buf []byte
					for _, s := range chain {
						sec, err := o.sector(s)
						if err != nil {
							break
						}
						buf = append(buf, sec...)
					}
					if uint32(len(buf)) > e.Size {
						buf = buf[:e.Size]
					}
					o.miniStream = buf
				}
			}
			break
		}
	}
	return o, nil
}

func decodeUTF16(b []byte) string {
	u := make([]uint16, 0, len(b)/2)
	for i := 0; i+1 < len(b); i += 2 {
		u = append(u, binary.LittleEndian.Uint16(b[i:i+2]))
	}
	return string(utf16.Decode(u))
}

func (o *oleReader) sector(id uint32) ([]byte, error) {
	off := oleHeaderSize + int(id)*o.sectorSize
	if off < 0 || off+o.sectorSize > len(o.data) {
		return nil, fmt.Errorf("OLE: sektor %d di luar batas", id)
	}
	return o.data[off : off+o.sectorSize], nil
}

func (o *oleReader) chain(start uint32) ([]uint32, error) {
	var out []uint32
	cur := start
	for cur < 0xFFFFFFFA {
		if int(cur) >= len(o.fat) {
			return nil, fmt.Errorf("OLE: FAT index %d di luar batas", cur)
		}
		out = append(out, cur)
		if len(out) > 1<<21 {
			return nil, errors.New("OLE: rantai sektor terlalu panjang")
		}
		cur = o.fat[cur]
	}
	return out, nil
}

func (o *oleReader) miniChain(start uint32) ([]uint32, error) {
	var out []uint32
	cur := start
	for cur < 0xFFFFFFFA {
		if int(cur) >= len(o.miniFat) {
			return nil, fmt.Errorf("OLE: miniFAT index %d di luar batas", cur)
		}
		out = append(out, cur)
		if len(out) > 1<<21 {
			return nil, errors.New("OLE: rantai mini sektor terlalu panjang")
		}
		cur = o.miniFat[cur]
	}
	return out, nil
}

// stream mengambil isi stream bernama (mis. "Workbook").
func (o *oleReader) stream(name string) ([]byte, error) {
	for _, e := range o.entries {
		if e.Type != 2 || !strings.EqualFold(e.Name, name) {
			continue
		}
		if e.Size == 0 {
			return nil, nil
		}
		// stream kecil (< cutoff 4096) disimpan di mini stream
		if e.Size < 4096 {
			chain, err := o.miniChain(e.Start)
			if err != nil {
				return nil, err
			}
			var buf []byte
			for _, s := range chain {
				off := int(s) * o.miniSize
				end := off + o.miniSize
				if end > len(o.miniStream) {
					end = len(o.miniStream)
				}
				if off > len(o.miniStream) {
					break
				}
				buf = append(buf, o.miniStream[off:end]...)
			}
			if uint32(len(buf)) > e.Size {
				buf = buf[:e.Size]
			}
			return buf, nil
		}
		chain, err := o.chain(e.Start)
		if err != nil {
			return nil, err
		}
		var buf []byte
		for _, s := range chain {
			sec, err := o.sector(s)
			if err != nil {
				return nil, err
			}
			buf = append(buf, sec...)
		}
		if uint32(len(buf)) > e.Size {
			buf = buf[:e.Size]
		}
		return buf, nil
	}
	return nil, fmt.Errorf("OLE: stream %q tidak ditemukan", name)
}
