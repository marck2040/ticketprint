## Default Permission

Permite listar impresoras, leer sus datos e imprimir tickets por GDI o ESC/POS.
No incluye `send_raw`, que manda bytes sin revisar a la impresora: agrégalo aparte con
`ticketprint:allow-send-raw` si lo necesitas.

#### This default permission set includes the following:

- `allow-list-printers`
- `allow-default-printer`
- `allow-printer-info`
- `allow-print`
- `allow-print-escpos`

## Permission Table

<table>
<tr>
<th>Identifier</th>
<th>Description</th>
</tr>


<tr>
<td>

`ticketprint:allow-default-printer`

</td>
<td>

Enables the default_printer command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-default-printer`

</td>
<td>

Denies the default_printer command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:allow-list-printers`

</td>
<td>

Enables the list_printers command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-list-printers`

</td>
<td>

Denies the list_printers command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:allow-print`

</td>
<td>

Enables the print command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-print`

</td>
<td>

Denies the print command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:allow-print-escpos`

</td>
<td>

Enables the print_escpos command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-print-escpos`

</td>
<td>

Denies the print_escpos command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:allow-printer-info`

</td>
<td>

Enables the printer_info command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-printer-info`

</td>
<td>

Denies the printer_info command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:allow-send-raw`

</td>
<td>

Enables the send_raw command without any pre-configured scope.

</td>
</tr>

<tr>
<td>

`ticketprint:deny-send-raw`

</td>
<td>

Denies the send_raw command without any pre-configured scope.

</td>
</tr>
</table>
