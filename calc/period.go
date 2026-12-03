package calc

import (
	"fmt"
	"time"
)

// PeriodDays returns the inclusive number of calendar days between ISO dates.
func PeriodDays(start, end string) (int, error) {
	from, err := time.Parse("2006-01-02", start)
	if err != nil {
		return 0, fmt.Errorf("periode mulai tidak valid: %w", err)
	}
	to, err := time.Parse("2006-01-02", end)
	if err != nil {
		return 0, fmt.Errorf("periode akhir tidak valid: %w", err)
	}
	if to.Before(from) {
		return 0, fmt.Errorf("periode akhir lebih awal dari periode mulai")
	}
	return int(to.Sub(from).Hours()/24) + 1, nil
}
