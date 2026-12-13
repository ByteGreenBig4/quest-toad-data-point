<h1 align="center">Quest Toad Data Point - SQL and NoSQL Query Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Quest Toad Data Point - SQL query builder, NoSQL data sources, cross-platform queries, data export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Quest Toad Data Point on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://bytegreenbig4.github.io/quest-toad-data-point/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Quest Toad Data Point

Quest Toad Data Point is a Windows desktop database query and development tool from Quest Software. It connects to relational databases and NoSQL sources, offering visual query builders, data export, and workflow automation from a single workspace.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Local or LAN database connection | Low-latency connection to data sources |
| Storage | 1 GB free space | 2 GB free space, SSD |
| .NET | .NET Framework 4.8 | Latest .NET Framework 4.8 update |

## Recipes
​
### Recipe 1: Connect to a SQL Server instance and browse its objects

Establish a connection and inspect the schema before writing queries.

1. Click **Connect** on the toolbar and pick **SQL Server** from the connection dialog.
2. Enter host, authentication, and database name, then click **Connect**.
3. Expand the connection node in the **Object Explorer** and drill into **Tables**.
4. Right-click any table and choose **View Details** to review columns and indexes.
​
**Gotcha:** Windows authentication fails silently if the client runs under a different user context than expected, so verify the login shown in the status bar.

### Recipe 2: Build a query visually and send it to the editor

Use the Query Builder to assemble a join without hand-writing SQL.

1. Open a new **SQL Editor** tab and click **Query Builder** in the toolbar.
2. Drag two related tables into the diagram pane and confirm the join line appears.
3. Check the columns you want in the grid pane and add a filter condition.
4. Click **Send to Editor** to generate the SQL, then press **F5** to run it.

**Gotcha:** The builder defaults to inner joins, so switch the join type explicitly or you will silently drop unmatched rows.

### Recipe 3: Query a NoSQL source alongside a relational database

Run a MongoDB or similar document query inside the same workspace as SQL.

1. Click **Connect** and select your NoSQL provider, then supply the connection string.
2. Open a **NoSQL Editor** tab and write the document query in the provider's syntax.
3. Execute with **F5** and inspect the returned documents in the grid.
4. Save the editor tab to keep both SQL and NoSQL queries in one project file.

**Gotcha:** Result grids render document fields as text, so nested arrays need the JSON viewer rather than the standard column view.

### Recipe 4: Export a result set to Excel or CSV

Move query output into a spreadsheet for reporting.

1. Run your query so the result grid is populated.
2. Right-click inside the result grid and choose **Export Wizard**.
3. Select **Excel** or **Delimited Text** as the target format and pick a file path.
4. Map columns, set the header row option, and click **Finish**.

**Gotcha:** Very large exports can time out against the default fetch size, so raise the row limit in the export options before starting.

### Recipe 5: Automate a recurring export as a scheduled script

Turn a manual export into a repeatable automation job.

1. In the **Automation** window, create a new script and add an **Execute SQL** step.
2. Point the step at your saved query file and configure the connection.
3. Add an **Export** step after it and set the output file template.
4. Set the schedule under **Job Properties** and enable the job.

**Gotcha:** Automation jobs run under the Windows service account, which may lack the database permissions your interactive login has.

### Recipe 6: Compare two result sets to spot differences

Diff the output of two queries to verify a migration or fix.

1. Run both queries in separate editor tabs so each result grid holds data.
2. Select the first grid and click **Compare** on the results toolbar.
3. Choose the second grid as the comparison target and pick the key columns.
4. Review the highlighted rows in the difference viewer.

**Gotcha:** Compare matches rows by the key columns you select, so leaving out a unique column produces misleading duplicate matches.

## FAQ

### Does Quest Toad Data Point support MongoDB and other NoSQL databases?
​
Yes. It connects to several NoSQL providers, including MongoDB, through dedicated connection types and a NoSQL editor tab, so document queries sit alongside relational queries in one project.

### Can I run the same query against several database platforms?

The SQL Editor lets you change the active connection for an open tab, and the Query Builder generates dialect-aware SQL, which makes cross-platform comparison practical without rewriting every statement.

### Where does Toad Data Point store saved connections and automation jobs?

Connections, projects, and automation scripts are saved in local project files and the application's settings directory, and automation jobs are managed through the Automation window rather than a separate server component.

### Does Toad Data Point work with Oracle and other non-Microsoft databases?

Yes. Oracle, PostgreSQL, MySQL, DB2, and several other relational platforms are supported through native or ODBC connections configured in the Connect dialog.

## Notes

Quest Toad Data Point is a commercial product of Quest Software. Windows, Excel, SQL Server, Oracle, PostgreSQL, MySQL, DB2, and MongoDB are trademarks of their respective owners. Feature availability and system behavior vary by product edition and release.

<!-- m:4c3c8d5213 -->
