package store

import (
	"encoding/json"
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

func setDefaultParams(t *testing.T, st *Store, p calc.Params) {
	t.Helper()
	b, err := json.Marshal(p)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := st.db.Exec(`UPDATE param_profiles SET params_json=? WHERE is_default=1`, string(b)); err != nil {
		t.Fatal(err)
	}
}

func TestStripDefaultHardcode(t *testing.T) {
	st, _ := openTest(t)

	setDefaultParams(t, st, calc.DefaultParams())
	if err := st.stripDefaultHardcode(); err != nil {
		t.Fatal(err)
	}
	p, _ := st.DefaultProfileParams()
	if len(p.DusPerPallet) != 0 || p.GridTotalRows != 0 {
		t.Errorf("profil default hardcode harus dikosongkan: %+v", p)
	}

	edited := calc.DefaultParams()
	edited.DusPerPallet["30X30"] = 999
	setDefaultParams(t, st, edited)
	if err := st.stripDefaultHardcode(); err != nil {
		t.Fatal(err)
	}
	p2, _ := st.DefaultProfileParams()
	if p2.DusPerPallet["30X30"] != 999 {
		t.Errorf("profil yang sudah diedit tidak boleh disentuh: %+v", p2)
	}
}

func TestNewStoreDefaultProfileEmpty(t *testing.T) {
	st, _ := openTest(t)
	p, _ := st.DefaultProfileParams()
	if len(p.DusPerPallet) != 0 || len(p.PalletsPerRow) != 0 || len(p.RowAllocPct) != 0 {
		t.Errorf("seed profil default harus kosong: %+v", p)
	}
	if p.Days != 0 || p.GridTotalRows != 0 {
		t.Errorf("seed profil default tidak boleh hardcode Days/GridTotalRows: %+v", p)
	}
}
