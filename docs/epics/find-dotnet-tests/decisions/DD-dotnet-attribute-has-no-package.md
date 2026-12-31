---
id: DD-dotnet-attribute-has-no-package
title: The .NET Attribute Has No Package
---
The attribute `Requirement` is a small class. A team writes it in its own tests, and chips gives no
package for it. chips looks only at the name.

**Why:** A package is code that a team must trust, find and update. A class of five lines is easier
to read than to install. And xUnit, NUnit and MSTest each have another attribute for a category, so
none of them is right for all teams.

**The price:** Each repository has its own copy of the class, and chips does not check them.
