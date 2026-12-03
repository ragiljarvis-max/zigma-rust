package main

import (
	"fmt"
	"os"
	"path/filepath"
)

var (
	dataDir  string
	dbPath   string
	portPath string
	lockPath string
	logPath  string
)

func resolvePaths(flagData string) error {
	if flagData != "" {
		dataDir = flagData
	} else if dir := portableDir(); dir != "" {
		dataDir = dir
	} else if dir, err := os.UserConfigDir(); err == nil {
		dataDir = filepath.Join(dir, "zigma")
	} else {
		return fmt.Errorf("tidak bisa menentukan folder data")
	}
	if err := os.MkdirAll(dataDir, 0o755); err != nil {
		return fmt.Errorf("gagal membuat folder data: %w", err)
	}
	dbPath = filepath.Join(dataDir, "zigma.db")
	portPath = filepath.Join(dataDir, "zigma.port")
	lockPath = filepath.Join(dataDir, "zigma.lock")
	logPath = filepath.Join(dataDir, "zigma.log")
	return nil
}

func portableDir() string {
	exe, err := os.Executable()
	if err != nil {
		return ""
	}
	if resolved, err := filepath.EvalSymlinks(exe); err == nil {
		exe = resolved
	}
	dir := filepath.Dir(exe)
	probe := filepath.Join(dir, ".zigma-write-test")
	if err := os.WriteFile(probe, nil, 0o644); err != nil {
		return ""
	}
	_ = os.Remove(probe)
	return filepath.Join(dir, "data")
}
