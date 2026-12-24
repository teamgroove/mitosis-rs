import { CommonModule } from "@angular/common";

import { Component, Input } from "@angular/core";

@Component({
  selector: "tag-list",
  standalone: true,
  imports: [CommonModule],
  template: `
    <section>
      <h2>{{title}}</h2>
      <button (click)="open = !open"
        ><ng-container *ngIf="open">Hide</ng-container
        ><ng-container *ngIf="!(open)">Show</ng-container></button
      >
      <ng-container *ngIf="open"
        ><ng-container *ngFor="let item of items"
          ><button
            [attr.class]="selected === item ? 'tag selected' : 'tag'"
            (click)="selected = item"
            >{{item}}</button
          ></ng-container
        >
        <p>Selected: {{selected || 'none'}}</p></ng-container
      >
    </section>
  `,
  styles: [
    `
      :host {
        display: contents;
      }
    `,
  ],
})
export default class TagList {
  @Input() title;
  @Input() items;

  open = true;
  selected = "";
}
