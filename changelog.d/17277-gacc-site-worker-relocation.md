- **Parallel lowering and global accessor sites.** With more than one
  lowering worker (`PERRY_CODEGEN_UNIT_JOBS=4`), a module whose callables
  read an accessor global such as `performance` could fail with
  `redefinition of global '@perry_gacc_site_…'`: the merge did not renumber
  those site words, nor the check build's `perry_wpfacts_cids_` constants.
  Both are now relocated with the other per-site families.
