{
  pkgs,
  ...
}:

{
  packages = [
    pkgs.gnumake
    pkgs.musl
  ];
  stdenv = pkgs.pkgsStatic.stdenv;
  languages.c.enable = true;
}
