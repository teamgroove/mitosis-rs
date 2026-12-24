<section>
  <h2>{{title}}</h2>
  <button>{% if open %}Hide{% endif %}</button>
  {% if open %}
  {% for item in items %}
  <button>{{item}}</button>
  {% endfor %}
  <p>
    Selected:
  </p>
  {% endif %}
</section>
