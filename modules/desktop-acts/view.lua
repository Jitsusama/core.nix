-- How Neovim shows a file the desktop was asked to open (show-file.sh
-- starts it on this alone, with no configuration of the account's): to
-- be read, and running nothing the file or its folder brings. A file's
-- own settings line is passed by, as is a folder's .nvim.lua, .nvimrc,
-- .exrc or .editorconfig; no plugin starts, so no language server, no
-- git and no archive reader is run on it; and a kind of file brings its
-- colours and nothing more. The account's colour scheme is the one part
-- of its Neovim worn here.

local o = vim.o

-- Only Neovim's own runtime is looked in: no folder of the system's, of
-- the account's or beside the file.
o.runtimepath = vim.env.VIMRUNTIME
o.packpath = ''
o.modeline = false
o.modelines = 0
o.exrc = false
vim.g.editorconfig = false
-- A kind is told by the file's name or its first lines and colours it;
-- what Neovim would set up or run for a kind is left out.
vim.cmd('filetype plugin off | filetype indent off | filetype on | syntax on')

-- Nothing is kept of it: no swap file, no undo, no backup, no history.
o.swapfile = false
o.undofile = false
o.backup = false
o.writebackup = false
o.shadafile = 'NONE'

-- The account's colours (modules/neovim's colour scheme, read from the
-- theme its home writes), looked for in its Neovim's folder for as long
-- as it takes to load them. Where it has none, Neovim's own stand.
local own = vim.fn.stdpath('config')
vim.opt.runtimepath:prepend(own)
local themed, theme = pcall(require, 'theme')
pcall(vim.cmd.colorscheme, 'jitsusama')
vim.opt.runtimepath:remove(own)

-- The page, as the account's Neovim lays one out (modules/neovim/init.lua).
o.number = true
o.relativenumber = true
o.statuscolumn =
  '%=%{v:virtnum ? "" : &rnu && v:relnum ? v:relnum .. " " : &nu || &rnu ? v:lnum .. " " : ""}'
o.cursorline = true
o.cursorlineopt = 'number'
vim.opt.fillchars = { eob = ' ', fold = ' ', diff = ' ', lastline = '…' }
o.scrolloff = 4
o.sidescrolloff = 8
o.wrap = false
o.linebreak = true
o.breakindent = true
o.list = true
vim.opt.listchars = { tab = '  ', trail = '·', extends = '…', precedes = '…', nbsp = '␣' }
o.ignorecase = true
o.smartcase = true
o.clipboard = 'unnamedplus'
o.laststatus = 3
o.ruler = false

-- One line says what is read and that it can't be changed: the file's
-- folder and its name, or that a session sent it, which has no name worth
-- reading.
local muted = themed and theme.muted or nil
local strong = themed and theme.strong or nil
vim.api.nvim_set_hl(0, 'ViewMuted', muted and { fg = muted } or { link = 'Comment' })
vim.api.nvim_set_hl(0, 'ViewStrong', strong and { fg = strong, bold = true } or { link = 'Title' })
local locked = themed and theme.marks and theme.marks.locked or 'read-only'
local named = vim.g.held and '%#ViewStrong#sent by a session'
  or "%#ViewMuted#%{fnamemodify(expand('%:p:h'), ':~')}/%#ViewStrong#%t"
o.statusline = ' ' .. named .. '%#ViewMuted#  ' .. locked
o.title = true
-- The whole path, however narrow the window: the launcher tells windows
-- apart by it.
o.titlelen = 0
o.titlestring = vim.g.held and '📝 sent by a session' or '📝 %F'

-- What a session sent is taken from its file as it is read: the page
-- holds it, the file is gone, and nothing can write it back.
if vim.g.held then
  vim.api.nvim_create_autocmd('BufReadPost', {
    once = true,
    callback = function(read)
      os.remove(vim.api.nvim_buf_get_name(read.buf))
      vim.bo[read.buf].buftype = 'nofile'
    end,
  })
end
