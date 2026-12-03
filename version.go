package main

import "fmt"

const AppVersion = "1.18.0"

var BuildStamp = "dev"

func AppVersionString() string { return fmt.Sprintf("ZIGMA-go v%s", AppVersion) }

const AppName = "zigma-go"
