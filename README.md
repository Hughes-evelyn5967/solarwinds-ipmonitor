<h1 align="center">Solarwinds Ipmonitor - Network Performance Monitoring for Windows 10/11</h1>

<p align="center"><i>Solarwinds Ipmonitor is a network performance monitoring tool that watches the health of routers, switches, servers and other SNMP-capable devices from a Windows desktop. IT infrastructure teams use it to discover what is on the network, keep an eye on interface traffic and get warned before a link or device fails.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Solarwinds Ipmonitor on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://hughes-evelyn5967.github.io/solarwinds-ipmonitor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Solarwinds Ipmonitor

Solarwinds Ipmonitor is a network performance monitoring application from SolarWinds, built for Windows desktops and small operations consoles. Unlike general purpose monitoring suites that expect you to assemble dashboards from scratch, it puts device discovery, SNMP polling and bandwidth charts into a single installable package aimed at IT infrastructure teams. It differs from lightweight ping utilities by keeping historical performance data, escalating alerts when a device stays down, and graphing interface traffic over time.

It was built for the day to day work of network administrators, helpdesk engineers and managed service providers who need to know whether a switch port is saturated or a router has dropped off the network. On Windows it runs as a desktop application, stores its polling data locally or on a connected SQL instance, and sits alongside remote access tools, ticketing systems and configuration managers. When a user calls about slow access to a file server, you open it to check the relevant interface rather than guessing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Wired Ethernet with access to monitored subnets | Dedicated management NIC on the monitoring VLAN |
| Storage | 10 GB free for application and polled data | 50 GB free on a fast SSD for longer retention |
| SNMP | SNMP v1/v2c on target devices | SNMP v3 where devices support it |

## What It Does

* Discovers devices on a subnet by sweeping IP ranges and identifying hosts that respond to SNMP or ICMP probes.
* Polls interfaces and device counters on a schedule so traffic and availability figures stay current.
* Charts bandwidth in and out per interface, letting you see whether a link is approaching saturation.
* Raises alerts when a device stops responding and escalates them through configured notification paths.
* Tracks uptime and response time for individual nodes so slow degradation shows up before a full outage.
* Keeps a device inventory with vendor, model and interface details collected automatically during discovery.
* Records historical poll results so you can look back at what a link was doing an hour or a week ago.

## Why It's Useful

A user calls to say the shared drive is slow, and the first question is whether the problem is the server, the switch port or the link between buildings. Without something polling those interfaces, you end up opening a terminal and pinging things by hand, which tells you almost nothing about bandwidth. Solarwinds Ipmonitor keeps that history running in the background, so the answer is a chart rather than a guess.

The other common situation is discovering what is actually on the network. A new office gets handed over with a 192.168.20.0/24 range and no documentation, and someone has to find the printers, access points and stray switches. Running a discovery sweep gives you a starting inventory instead of walking the building with a laptop. It also means a device that vanishes from the network later is easier to notice because it was on the list yesterday.

Alert escalation matters for teams that are not watching a screen all day. A single dropped ping is noise, but a switch that has been unreachable for ten minutes is worth a phone call. Setting an escalation path once means the tool nudges the right person without anyone remembering to check.

## Getting Started

1. Download the installer from the vendor's site and run it on the Windows machine that will act as your monitoring host. Accept the default install path unless you have a reason to move it.
2. Launch Solarwinds Ipmonitor and let the setup wizard run the first discovery. Enter the IP range of the subnet you want to monitor and supply an SNMP community string that your devices accept.
3. Review the list of discovered nodes and untick anything you do not care about, such as guest laptops or printers, so polling stays focused.
4. Open Settings > Polling and set the interface poll interval to five minutes, which is a reasonable balance between detail and load for a small network.
5. Wait one or two poll cycles, then open the node detail view for a core switch and confirm that interface charts are populating with data.
6. Go to Settings > Alerts and enable the default down-device alert so the tool starts notifying you when something stops responding.

## Common Tasks

**Find devices on a new subnet.** Open Discovery > Network Sonar, enter the subnet range, and supply the SNMP credential. Run the scan and review the results before adding nodes to monitoring.

**Check whether a link is saturated.** Select the device in the node list, open its interface tab, and pick the uplink interface. The bandwidth chart shows in and out traffic over the retention window, so spikes and sustained load are visible at a glance.

**Set up an alert for a critical switch.** Right-click the node, choose Alert > Add Alert, select the down-device trigger, and assign an escalation path with the right contact. Save it and the alert fires on the next failed poll.

**Compare this week's traffic to last week's.** Open the interface chart, switch the time range to the last seven days, and hover the graph to read peak figures. Overlaying the previous period makes recurring busy hours obvious.

## FAQ

### Can Solarwinds Ipmonitor monitor devices on more than one subnet?
Yes. Discovery runs per range, so you can add as many subnets as your polling host can reach, provided routing and firewall rules allow SNMP traffic through to those ranges.

### Does it need an agent installed on each monitored device?
No. It polls devices remotely over SNMP and ICMP, so routers, switches and servers only need SNMP enabled and a credential configured. Nothing is installed on the target hardware.

### How much history does it keep by default?
Retention depends on your poll interval and database size. The default settings keep a few weeks of detailed interface data, and you can extend retention by raising the retention period in the storage settings.

### Can alerts go to email or a ticketing system?
Alert actions can send email through an SMTP server and can trigger external scripts. That scripting hook is how most teams push incidents into a ticketing system or chat channel.

## Notes

Solarwinds Ipmonitor is a product of SolarWinds Worldwide, LLC. SolarWinds and Ipmonitor are trademarks of their respective owner. This page is an independent explainer and is not published by or endorsed by SolarWinds.